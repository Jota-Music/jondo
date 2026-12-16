use crate::catalog::domain::Source;
use crate::shared::i18n::t;
use crate::shell::views::App;

use super::super::*;

impl App {
    pub(super) fn youtube_event(&mut self, event: Event, cx: &mut gpui::App) {
        match event {
            Event::YouTubeLibrary(token, result) => {
                if token != self.settings.read(cx).youtube_load {
                    return;
                }

                match result {
                    Ok(playlists) => {
                        log::info!("youtube: library loaded: {} playlists", playlists.len());
                        let snapshot = playlists.clone();
                        self.library
                            .update(cx, |library, _| library.youtube = playlists);
                        self.settings
                            .update(cx, |settings, _| settings.youtube_expired = false);
                        self.touch_library();

                        // the snapshot the next launch paints from, as Jota
                        // writes it under `youtube/page`
                        self.jobs.task(move || {
                            let summaries: Vec<
                                crate::settings::views::storage::cache::wire::Summary,
                            > = snapshot
                                .iter()
                                .map(crate::settings::views::storage::cache::wire::Summary::from)
                                .collect();
                            if let Err(error) = crate::settings::views::storage::cache::put(
                                "youtube/page",
                                &summaries,
                                None,
                            ) {
                                log::debug!("youtube page: {error}");
                            }
                        });
                    }

                    Err(error) if crate::catalog::views::adapters::youtube::expired(&error) => {
                        log::info!("youtube: session expired: {error}");
                        self.settings
                            .update(cx, |settings, _| settings.youtube_expired = true);
                        if !self.store.youtube_browser.is_empty() {
                            self.refresh_browser(true, cx);
                        } else if !self.settings.read(cx).youtube_rescue {
                            self.notify(t("The YouTube session expired. Import it again."));
                        }
                    }
                    Err(error) => log::warn!("youtube: library: {error}"),
                }
            }
            Event::YouTubeSearch(query, result) => {
                if self.pages.search.state.query == query {
                    let result = result.map(|videos| {
                        videos
                            .into_iter()
                            .map(|video| video.song())
                            .collect::<Vec<_>>()
                    });
                    let ok = result.is_ok();
                    self.pages.search.state.songs.settle(result);
                    if ok {
                        self.pages.search.state.scroll_top = true;
                    }
                }
            }
            Event::YouTubeVideos(query, result) => {
                if self.editor.query == query {
                    self.editor.results.settle(result);
                }
            }
            Event::YouTubeLink { id, video } => {
                if let Some(video) = video
                    && self.store.link(&id, &video)
                {
                    self.player.update(cx, |player, _| {
                        if let Some(current) = player.queue.current_mut()
                            && current.id == id
                        {
                            current.video_id = Some(crate::catalog::domain::id::video(&video));
                        }
                    });

                    self.persist(cx);
                    self.prefetch(cx);
                }
            }
            Event::YouTubePreview { token, result } => {
                let preview = &mut self.preview;
                let loaded = self
                    .player
                    .update(cx, |player, _| preview.load(player, token, result));
                if let Err(error) = loaded {
                    self.stop_preview(cx);
                    self.fail(t("Could not play this video."));
                    log::warn!("youtube preview: {error}");
                }
            }
            Event::YouTubeChannels(query, result) => {
                if self.pages.search.state.query == query {
                    self.pages.search.state.channels.settle(result);
                }
            }
            Event::YouTubePlaylists(query, result) => {
                if self.pages.search.state.query == query {
                    self.pages.search.state.playlists.settle(result);
                }
            }
            Event::YouTubePlaylist(id, result) => match result {
                Ok(playlist) => {
                    self.playlist_ready(id, playlist, Source::YouTube, true, cx);
                }
                Err(error) => self.playlist_failed(id, Source::YouTube, error, cx),
            },
            Event::YouTubeChannel(id, result) => match result {
                Ok(channel) => {
                    self.catalog
                        .update(cx, |catalog, _| catalog.channels.ready(id, channel));
                    self.touch_library();
                }
                Err(error) => {
                    log::warn!("youtube channel {id}: {error}");
                    self.catalog
                        .update(cx, |catalog, _| catalog.channels.fail(id, error));
                }
            },

            Event::YouTubeStream {
                token,
                song,
                start,
                play,
                result,
            } => {
                if token != self.play_token {
                    return;
                }

                match result {
                    Ok(stream) => {
                        // The queue moved while this stream was resolving: the
                        // answer belongs to a row that is no longer the one
                        // playing, so it must not start, nor write its video
                        // onto whatever is there now.
                        let current = self
                            .player
                            .read(cx)
                            .current()
                            .map(|current| current.id.clone());
                        if current.as_deref() != Some(song.id.as_str()) {
                            log::debug!("youtube: {} is no longer queued", song.id);
                            return;
                        }

                        let linked = song.video().unwrap_or_default().to_owned();
                        self.player.update(cx, |player, _| {
                            if let Some(current) = player.queue.current_mut() {
                                current.video_id = song.video_id.clone();
                            }
                        });

                        self.store.link(&song.id, &linked);
                        self.player.update(cx, |player, _| {
                            if play {
                                player.start(stream, start);
                            } else {
                                player.prepare(stream, start);
                            }
                        });

                        self.persist(cx);
                    }
                    Err(error) => {
                        self.player
                            .update(cx, |player, _| player.fail(error.clone()));
                        self.fail(error);
                    }
                }
            }
            _ => {}
        }
    }
}
