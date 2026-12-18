use crate::catalog::domain::Source;
use crate::shared::i18n::t;
use crate::shell::views::App;

use super::super::*;

impl App {
    /// The settings and the toast every Spotify failure reports; the caller
    /// keeps its own recovery (a retry arm or a catalog error) beside it.
    fn spotify_failed(&mut self, error: String, cx: &mut gpui::App) {
        self.settings
            .update(cx, |settings, _| settings.spotify = SpotifyState::Failed);
        self.settings
            .update(cx, |settings, _| settings.error = Some(error.clone()));
        self.fail(error);
    }

    pub(super) fn spotify_event(&mut self, event: Event, cx: &mut gpui::App) {
        match event {
            Event::SpotifyLogin(Ok(login)) => {
                self.store.spotify_at = crate::shared::kernel::app::clock::now_ms();
                self.store.spotify = Some(login.auth);
                self.adopt_spotify(login.session, cx);
                self.notify(t("Signed in to Spotify"));
            }
            Event::SpotifyLogin(Err(error)) => {
                self.spotify_failed(error, cx);
                self.arm_spotify(cx);
            }
            Event::SpotifyResumed(session) => self.adopt_spotify(session, cx),
            Event::SpotifyLibrary(result) => {
                self.library
                    .update(cx, |library, _| library.load.loading = false);
                match result {
                    Ok(playlists) => {
                        log::info!("spotify: library loaded: {} playlists", playlists.len());
                        self.library.update(cx, |library, _| {
                            library.spotify = playlists;
                            library.load.error = None;
                        });
                        self.cache_library(cx);
                        self.touch_library();
                        if self.store.spotify.is_some() {
                            self.settings
                                .update(cx, |settings, _| settings.spotify = SpotifyState::On);
                            self.settings
                                .update(cx, |settings, _| settings.error = None);
                        }
                    }
                    Err(error) => {
                        self.spotify_failed(error.clone(), cx);
                        self.library
                            .update(cx, |library, _| library.load.error = Some(error));
                        self.arm_spotify(cx);
                    }
                }
            }
            Event::SpotifyPlaylist(id, result) => match result {
                Ok(playlist) => {
                    // Radio is recomputed on every open, so it never reaches
                    // the on-disk playlist cache.
                    let cacheable = !id.starts_with("spotify:radio:");
                    self.playlist_ready(id, playlist, Source::Spotify, cacheable, cx);
                }
                Err(error) => self.playlist_failed(id, Source::Spotify, error, cx),
            },
            Event::SpotifyAlbum(id, result) => match result {
                Ok(album) => {
                    self.catalog.update(cx, |catalog, _| {
                        catalog.albums.ready(id.clone(), album.clone())
                    });
                    self.touch_library();
                    if self.pending_album.as_deref() == Some(&id) {
                        self.pending_album = None;
                        if !album.tracks.is_empty() {
                            self.play_list(album.tracks, 0, cx);
                        }
                    }
                }
                Err(error) => {
                    log::warn!("spotify album {id}: {error}");
                    if self.pending_album.as_deref() == Some(&id) {
                        self.pending_album = None;
                    }

                    self.catalog
                        .update(cx, |catalog, _| catalog.albums.fail(id, error));
                }
            },
            Event::SpotifyArtist(id, result) => match result {
                Ok(artist) => {
                    self.catalog.update(cx, |catalog, _| {
                        catalog
                            .discography
                            .retain(|(artist_id, _)| artist_id != &id);
                        catalog.artists.ready(id.clone(), artist);
                    });
                    if matches!(&self.route, Route::Artist(current) if current == &id) {
                        self.ensure_artist_meta(&id, cx);
                    }

                    self.touch_library();
                }
                Err(error) => {
                    log::warn!("spotify artist {id}: {error}");
                    self.catalog
                        .update(cx, |catalog, _| catalog.artists.fail(id, error));
                }
            },
            Event::SpotifyDiscography(artist_id, group, result) => {
                let discography = self.catalog.update(cx, |catalog, _| {
                    catalog
                        .discography_loading
                        .remove(&(artist_id.clone(), group.clone()));
                    catalog
                        .discography
                        .insert((artist_id.clone(), group.clone()));
                    if let Ok(albums) = result
                        && let Some(artist) = catalog.artists.value_mut(&artist_id)
                    {
                        for album in albums {
                            if let Some(current) =
                                artist.albums.iter_mut().find(|item| item.id == album.id)
                            {
                                *current = album;
                            }
                        }
                    }

                    // the enriched releases go back to the file, so the next run
                    // opens the artist with the covers this one just fetched
                    catalog.artists.value(&artist_id).map(|artist| {
                        crate::settings::views::storage::cache::wire::Discography {
                            name: artist.name.clone(),
                            uri: artist.id.clone(),
                            albums: artist
                                .albums
                                .iter()
                                .map(crate::settings::views::storage::cache::wire::AlbumSummary::from)
                                .collect(),
                        }
                    })
                });

                if let Some(discography) = discography {
                    let artist_id = artist_id.clone();
                    self.jobs.task(move || {
                        let name = format!("spotify/discography/{artist_id}");
                        if let Err(error) =
                            crate::settings::views::storage::cache::put(&name, &discography, None)
                        {
                            log::debug!("spotify discography: {error}");
                        }
                    });
                }

                self.touch_library();
            }
            Event::SpotifyFollowing(result) => {
                self.library.update(cx, |library, _| {
                    library.following.loading = false;
                    library.following.value = Some(());
                });
                match result {
                    Ok(follows) => {
                        self.library.update(cx, |library, _| {
                            library.follows = follows;
                            library.following.error = None;
                        });
                        self.ensure_follow_meta(cx);
                        self.touch_library();
                    }
                    Err(error) => {
                        log::warn!("spotify following: {error}");
                        self.library
                            .update(cx, |library, _| library.following.error = Some(error));
                    }
                }
            }
            Event::SpotifyFriends(result) => match result {
                Ok(friends) => {
                    self.library
                        .update(cx, |library, _| library.friends = friends);
                    self.ensure_follow_meta(cx);
                    self.touch_library();
                }
                Err(error) => log::debug!("spotify friends: {error}"),
            },
            Event::SpotifyUser(username, result) => match result {
                Ok(user) => {
                    self.catalog
                        .update(cx, |catalog, _| catalog.users.ready(username, user));
                    self.touch_library();
                }
                Err(error) => {
                    log::warn!("spotify user {username}: {error}");
                    self.catalog
                        .update(cx, |catalog, _| catalog.users.fail(username, error));
                }
            },
            Event::SpotifyCatalog(query, result) => {
                if self.catalog.read(cx).query != query {
                    return;
                }

                self.catalog.update(cx, |catalog, _| match result {
                    Ok(search) => catalog.search.settle(Ok(search)),
                    Err(error) => {
                        catalog.failed = Some(catalog.query.clone());
                        catalog.search.settle(Err(error));
                    }
                });
            }
            Event::SpotifyFailed(error) => {
                self.spotify_failed(error.clone(), cx);
                self.arm_spotify(cx);
                self.catalog.update(cx, |catalog, _| {
                    if catalog.pending.take().is_some() {
                        catalog.search.settle(Err(error));
                    }
                });
            }
            _ => {}
        }
    }
}
