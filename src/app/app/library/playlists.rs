use crate::music::domain::Playlist;
use crate::music::spotify;
use crate::shared::refresh::stale;

use crate::app::{Event, cache, views::App};

const IN_MEMORY_PLAYLISTS: usize = 4;

/// How long a cached playlist paints before the source is asked again.
const FRESH: i64 = 15 * 60 * 1000;

impl App {
    pub fn ensure_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).playlists.waiting(id) {
            return;
        }

        if let Some((playlist, saved)) = cache::get(id) {
            self.remember(id, playlist, cx);
            if !stale(saved, FRESH) {
                return;
            }
        }

        self.load_playlist(id, cx);
    }

    pub(crate) fn remember(&mut self, id: &str, playlist: Playlist, cx: &mut gpui::App) {
        self.catalog.update(cx, |catalog, _| {
            catalog.playlists.ready(id.to_owned(), playlist);
            catalog.recent.retain(|item| item != id);
            catalog.recent.push_back(id.to_owned());
            // ponytail: evicted ids keep their scroll handles; a few map entries
            // per forgotten playlist, prune them from the window if it grows.
            while catalog.recent.len() > IN_MEMORY_PLAYLISTS {
                let Some(oldest) = catalog.recent.pop_front() else {
                    break;
                };

                catalog.playlists.remove(&oldest);
            }
        });
        self.touch_library();
    }

    pub fn reload_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).playlists.loading(id) {
            return;
        }

        self.load_playlist(id, cx);
    }

    pub(super) fn load_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if id.starts_with("local:playlist:") {
            return;
        }

        if let Some(youtube_id) = id.strip_prefix("youtube:playlist:") {
            if !self
                .catalog
                .update(cx, |catalog, _| catalog.playlists.fetch(id))
            {
                return;
            }

            let id = id.to_owned();
            let youtube_id = youtube_id.to_owned();
            let youtube = self.youtube.clone();
            self.jobs.spawn(async move {
                let result = youtube.playlist(&youtube_id).await;
                Event::YouTubePlaylist(id, result)
            });
            return;
        }

        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        if let Some(track) = id.strip_prefix("spotify:radio:") {
            if !self
                .catalog
                .update(cx, |catalog, _| catalog.playlists.fetch(id))
            {
                return;
            }

            let id = id.to_owned();
            let track = track.to_owned();
            let http = self.http.clone();
            self.jobs.spawn(async move {
                let result = spotify::radio(&http, &session, &track).await;
                Event::SpotifyPlaylist(id, result)
            });
            return;
        }

        if id.starts_with("spotify:collection:") {
            if !self
                .catalog
                .update(cx, |catalog, _| catalog.playlists.fetch(id))
            {
                return;
            }

            let id = id.to_owned();
            let http = self.http.clone();
            self.jobs.spawn(async move {
                let result = spotify::liked(&http, &session).await;
                Event::SpotifyPlaylist(id, result)
            });
            return;
        }

        let Some(spotify_id) = id.strip_prefix("spotify:playlist:") else {
            return;
        };

        if !self
            .catalog
            .update(cx, |catalog, _| catalog.playlists.fetch(id))
        {
            return;
        }

        let id = id.to_owned();
        let spotify_id = spotify_id.to_owned();
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = spotify::playlist(&http, &session, &spotify_id).await;
            Event::SpotifyPlaylist(id, result)
        });
    }
}
