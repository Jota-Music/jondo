use crate::app::{Event, Route, SearchState, SearchType, SpotifyState, views::App};
use crate::music::domain::id;
use crate::music::domain::link::{YoutubeRef, direct_url, youtube_ref};
use crate::music::spotify;
use crate::shared::i18n::t;

impl App {
    pub fn ensure_catalog(&mut self, query: &str, cx: &mut gpui::App) {
        {
            let catalog = self.catalog.read(cx);
            if catalog.failed.as_deref() == Some(query) {
                return;
            }

            if catalog.query == query && (catalog.search.value.is_some() || catalog.search.loading)
            {
                return;
            }
        }

        let Some(session) = self.settings.read(cx).auth.clone() else {
            if self.store.spotify.is_some() {
                self.await_catalog(query, cx);
            }

            return;
        };

        self.catalog.update(cx, |catalog, _| {
            catalog.pending = None;
            catalog.begin(query);
        });
        let http = self.http.clone();
        let query = query.to_owned();
        self.jobs.spawn(async move {
            let result = spotify::search(&http, &session, &query).await;
            Event::SpotifyCatalog(query, result)
        });
    }

    /// Holds a query until the stored session finishes connecting. Without
    /// this a search typed during startup fell through to YouTube, which also
    /// rewrote the chosen source and left every later search on YouTube.
    fn await_catalog(&mut self, query: &str, cx: &mut gpui::App) {
        self.catalog.update(cx, |catalog, _| {
            catalog.pending = Some(query.to_owned());
            catalog.begin(query);
        });
    }

    pub(crate) fn open_catalog(&mut self, query: &str, _cx: &mut gpui::App) {
        self.pages.search.query = query.to_owned();
        self.history
            .open(Route::Catalog(SearchType::Track, query.to_owned()));
        self.route = self.history.current().clone();
    }

    pub(crate) fn open_spotify(&mut self, kind: &str, id: String, cx: &mut gpui::App) {
        match kind {
            "track" => self.catalog_track(id, cx),
            "user" => self.navigate(Route::User(id::user(&id)), cx),
            "album" => self.navigate(Route::Album(id::album(&id)), cx),
            "artist" => self.navigate(Route::Artist(id::artist(&id)), cx),
            "playlist" => self.navigate(
                Route::Playlist(id::playlist(&format!("spotify:playlist:{id}"))),
                cx,
            ),
            _ => {}
        }
    }

    pub(crate) fn catalog_track(&mut self, query: String, cx: &mut gpui::App) {
        let Some(session) = self.settings.read(cx).auth.clone() else {
            if self.store.spotify.is_none() {
                self.fail(t("Connect Spotify to search its catalog"));
                return;
            }

            self.open_catalog(&query, cx);
            if self.settings.read(cx).spotify == SpotifyState::Failed {
                let error = self
                    .settings
                    .read(cx)
                    .error
                    .clone()
                    .unwrap_or_else(|| t("Spotify is unavailable").to_owned());
                self.catalog.update(cx, |catalog, _| {
                    catalog.search.loading = false;
                    catalog.search.error = Some(error);
                });
            } else {
                self.await_catalog(&query, cx);
                self.notify(t("Connecting to Spotify…"));
            }

            return;
        };

        self.open_catalog(&query, cx);
        self.catalog.update(cx, |catalog, _| {
            catalog.pending = None;
            catalog.begin(&query);
        });
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = spotify::search(&http, &session, &query).await;
            Event::SpotifyCatalog(query, result)
        });
    }

    /// Runs the search a route names. Entering from the header opens the history
    /// step; going back or forward lands here instead, so the page shows the
    /// results the step was about and not the last query typed.
    pub(crate) fn search_route(&mut self, query: String, _cx: &mut gpui::App) {
        self.pages.search.query = query.clone();

        let reference = youtube_ref(&query);
        let direct = reference.is_some() || direct_url(&query);
        let playlists = !direct || matches!(&reference, Some(YoutubeRef::Playlist(_)));
        let videos = !direct || !playlists;
        let channels = !direct;
        let tab = if matches!(&reference, Some(YoutubeRef::Playlist(_))) {
            "playlists"
        } else {
            "videos"
        };

        let list = self.pages.search.state.list;
        let mut search = SearchState {
            query: query.clone(),
            scroll_top: true,
            tab: tab.to_owned(),
            list,
            ..Default::default()
        };
        search.songs.loading = videos;
        search.channels.loading = channels;
        search.playlists.loading = playlists;
        self.pages.search.state = search;

        let youtube = self.youtube.clone();
        if videos {
            let videos = youtube.clone();
            let video_query = query.clone();
            self.jobs.spawn(async move {
                let result = videos.search(&video_query).await;
                Event::YouTubeSearch(video_query, result)
            });
        }

        if channels {
            let channels = youtube.clone();
            let channel_query = query.clone();
            self.jobs.spawn(async move {
                let result = channels.search_channels(&channel_query).await;
                Event::YouTubeChannels(channel_query, result)
            });
        }

        if playlists {
            let playlists = youtube;
            let playlist_query = query.clone();
            self.jobs.spawn(async move {
                let result = playlists.search_playlists(&playlist_query).await;
                Event::YouTubePlaylists(playlist_query, result)
            });
        }
    }
}
