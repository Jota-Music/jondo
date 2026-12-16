mod drain;
mod spotify;
mod system;
mod youtube;

use crate::catalog::domain::Source;
use crate::library::domain::Playlist;
use crate::shell::views::App;

use super::cache;

impl App {
    /// Writes the Spotify shelf to its cache from a background job.
    pub(super) fn cache_library(&mut self, cx: &mut gpui::App) {
        let cached = self.library.read(cx).spotify.clone();
        let user = self.settings.read(cx).user.clone();
        self.jobs.task(move || cache::save_library(&user, &cached));
    }

    /// A playlist reached from either source: both keep its cache and the
    /// library row in step, then hand it to a pending play or shuffle. Only
    /// Spotify recomputes radios, so only it skips the cache.
    pub(super) fn playlist_ready(
        &mut self,
        id: String,
        playlist: Playlist,
        source: Source,
        cacheable: bool,
        cx: &mut gpui::App,
    ) {
        if self.sync_saved(&playlist) {
            self.persist(cx);
        }

        if cacheable {
            let cached = playlist.clone();
            self.jobs.task(move || cache::put(&cached));
        }

        let mut changed = false;
        self.library.update(cx, |library, _| {
            let list = match source {
                Source::YouTube => &mut library.youtube,
                _ => &mut library.spotify,
            };
            if let Some(summary) = list.iter_mut().find(|item| item.id == id) {
                changed = summary.track_count != playlist.track_count;
                summary.track_count = playlist.track_count;
                if summary.cover.is_none() {
                    summary.cover = playlist.cover.clone();
                }
            }
        });

        if changed && source == Source::Spotify {
            self.cache_library(cx);
        }

        self.remember(&id, playlist.clone(), cx);
        if self.pending_play.as_deref() == Some(&id) {
            self.pending_play = None;
            self.start_playlist(&playlist, cx);
        } else if self.pending_shuffle.as_deref() == Some(&id) {
            self.pending_shuffle = None;
            self.start_shuffle(&playlist, cx);
        }
    }

    /// The same page failed: the open page gets the error and a pending play or
    /// shuffle is dropped instead of waiting for an answer that will not come.
    pub(super) fn playlist_failed(
        &mut self,
        id: String,
        source: Source,
        error: String,
        cx: &mut gpui::App,
    ) {
        log::warn!("{source:?} playlist {id}: {error}");
        self.catalog
            .update(cx, |catalog, _| catalog.playlists.fail(id.clone(), error));
        if self.pending_play.as_deref() == Some(&id) {
            self.pending_play = None;
        }

        if self.pending_shuffle.as_deref() == Some(&id) {
            self.pending_shuffle = None;
        }
    }
}
