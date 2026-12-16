use std::time::Duration;

use crate::shell::views::App;

use crate::player::views::adapters::Tick;

use super::*;

impl App {
    /// One look at everything the use cases own: pending work, loaded events
    /// and the playback clock. Returns whether the frame has something new to
    /// paint.
    pub fn pump(&mut self, cx: &mut gpui::App) -> bool {
        let mut changed = self.covers.poll();
        changed |= self.drain_events(cx);
        if self
            .clipboard
            .pending
            .as_ref()
            .is_some_and(|link| self.clipboard_redundant(link, cx))
        {
            self.clipboard.pending = None;
            changed = true;
        }

        let preview = &mut self.preview;
        self.player.update(cx, |player, _| preview.tick(player));
        changed |= self.sync_sessions(cx);
        changed |= self.tick_spotify(cx);
        self.tick_presence(cx);
        #[cfg(not(target_os = "android"))]
        {
            changed |= self.tick_backup(cx);
        }

        self.room_tick(cx);

        match self.player.update(cx, |player, _| player.tick()) {
            Tick::Ended => {
                changed = true;
                self.next(cx);
            }
            Tick::Failed(error) => {
                changed = true;
                self.recover(error, cx);
            }
            Tick::Idle => {}
        }

        if self.player.update(cx, |player, _| player.settle()) {
            changed = true;
        }

        if let Some(toast) = &self.toast
            && toast.at.elapsed() > Duration::from_secs(4)
        {
            self.toast = None;
            changed = true;
        }

        changed
    }

    /// Drops the entities behind pages the route already left. A page reads its
    /// entity by id, so the one on screen stays and everything else is one
    /// fetch away; without this, a session that browses keeps every album,
    /// artist, channel and profile it ever opened. Following is skipped: its
    /// shelf reads the followed entities to fill the names and avatars it
    /// paints.
    pub(crate) fn trim(&mut self, cx: &mut gpui::App) {
        let route = self.route.clone();
        if !matches!(route, Route::Following) {
            let album = match &route {
                Route::Album(id) => Some(id),
                _ => None,
            };
            let artist = match &route {
                Route::Artist(id) => Some(id),
                _ => None,
            };
            let channel = match &route {
                Route::Channel(id) => Some(id),
                _ => None,
            };
            let user = match &route {
                Route::User(id) => Some(id),
                _ => None,
            };

            self.catalog.update(cx, |catalog, _| {
                catalog
                    .albums
                    .retain(|key| album.is_some_and(|id| id == key));
                catalog
                    .artists
                    .retain(|key| artist.is_some_and(|id| id == key));
                catalog
                    .channels
                    .retain(|key| channel.is_some_and(|id| id == key));
                catalog.users.retain(|key| user.is_some_and(|id| id == key));
            });
        }

        let playlist = match &route {
            Route::Playlist(id) => Some(id),
            _ => None,
        };
        self.catalog.update(cx, |catalog, _| {
            catalog
                .playlists
                .retain(|key| playlist.is_some_and(|id| id == key));
            catalog
                .recent
                .retain(|key| playlist.is_some_and(|id| id == key));
        });

        // A table holds the songs of a list page. With no list on screen it is
        // the copy nobody is painting, so it goes with the rest.
        let list = matches!(
            route,
            Route::Playlist(_)
                | Route::Album(_)
                | Route::Artist(_)
                | Route::Channel(_)
                | Route::Catalog(_, _)
                | Route::Search(_)
        );
        if !list {
            self.models.table = Table::default();
        }
    }
}
