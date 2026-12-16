use crate::shell::views::App;

use crate::catalog::domain::Song;
use crate::catalog::views::adapters::spotify;
use crate::shared::i18n::t;
use crate::shell::domain::Route;
use crate::shell::domain::link::{Link, Target};

use super::*;

impl App {
    pub fn navigate(&mut self, route: Route, cx: &mut gpui::App) {
        match &route {
            Route::Playlist(id) => self.ensure_playlist(id, cx),
            Route::Album(id) => self.ensure_album(id, cx),
            Route::Artist(id) => self.ensure_artist(id, cx),
            Route::User(username) => self.ensure_user(username, cx),
            Route::Channel(id) => self.ensure_channel(id, cx),
            Route::Catalog(SearchType::Track, query)
                if self.catalog.read(cx).failed.as_deref() != Some(query) =>
            {
                self.catalog.update(cx, |catalog, _| catalog.failed = None);
            }
            _ => {}
        }

        self.history.open(route);
        self.route = self.history.current().clone();
        self.ensure_route(cx);
    }

    /// Loads whatever the current route needs, painting the cached copy first
    /// and asking again once it is stale. Route entry calls it after clearing
    /// the cache it wants refreshed; history calls it too, so the page never
    /// starts a request from `render`.
    pub(crate) fn ensure_route(&mut self, cx: &mut gpui::App) {
        match self.route.clone() {
            Route::Playlist(id) => self.ensure_playlist(&id, cx),
            Route::Album(id) => self.ensure_album(&id, cx),
            Route::Artist(id) => {
                self.ensure_artist(&id, cx);
                self.ensure_artist_meta(&id, cx);
            }
            Route::User(username) => self.ensure_user(&username, cx),
            Route::Channel(id) => self.ensure_channel(&id, cx),
            Route::Search(query) => self.search_route(query, cx),
            Route::Catalog(SearchType::Track, query) => self.ensure_catalog(&query, cx),
            Route::Following => {
                self.ensure_following(cx);
                self.ensure_follow_meta(cx);
            }
            Route::Rooms => {
                if self.rooms.read(cx).relay.trim().is_empty() {
                    return;
                }

                if self.rooms.read(cx).checked_at.is_none()
                    && self.rooms.read(cx).check_due.is_none()
                    && !self.rooms.read(cx).checking
                {
                    self.rooms.update(cx, |rooms, _| rooms.schedule_check());
                }

                self.ensure_room_statuses(cx);
            }
            Route::Settings => {
                if !self.rooms.read(cx).relay.trim().is_empty() {
                    self.rooms.update(cx, |rooms, _| rooms.schedule_check());
                }

                self.ensure_browsers(cx);
                self.ensure_update(cx);
            }
            _ => {}
        }
    }

    pub fn route_back(&mut self, cx: &mut gpui::App) -> bool {
        if self.history.back() {
            self.route = self.history.current().clone();
            self.ensure_route(cx);
            return true;
        }

        false
    }

    pub fn route_forward(&mut self, cx: &mut gpui::App) -> bool {
        if self.history.forward() {
            self.route = self.history.current().clone();
            self.ensure_route(cx);
            return true;
        }

        false
    }

    pub fn select_single(&mut self, id: &str, index: usize) {
        self.selection = vec![id.to_owned()];
        self.anchor = Some(index);
    }

    pub fn select_toggle(&mut self, id: &str, index: usize) {
        if let Some(position) = self.selection.iter().position(|item| item == id) {
            self.selection.remove(position);
        } else {
            self.selection.push(id.to_owned());
        }

        self.anchor = if self.selection.is_empty() {
            None
        } else {
            Some(index)
        };
    }

    pub fn select_all(&mut self, songs: &[Song]) {
        for song in songs {
            if !self.selection.iter().any(|id| id == &song.id) {
                self.selection.push(song.id.clone());
            }
        }
    }

    pub fn enqueue(&mut self, songs: Vec<Song>, cx: &mut gpui::App) {
        if songs.is_empty() {
            return;
        }

        // Adds land right after the playing track, so they are the next to
        // play, and an empty queue starts playing them.
        let (idle, at) = {
            let player = self.player.read(cx);
            let idle = player.queue.songs.is_empty();
            (idle, if idle { 0 } else { player.queue.at + 1 })
        };
        self.player
            .update(cx, |player, _| player.queue.insert(songs, at));
        if idle {
            self.play_current(cx);
        }

        self.persist(cx);
    }

    pub fn select_range(&mut self, ids: &[String], anchor: usize, index: usize) {
        let start = anchor.min(index);
        let end = anchor.max(index);
        self.selection = ids
            .get(start..=end)
            .map(|slice| slice.to_vec())
            .unwrap_or_default();
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
        self.anchor = None;
    }

    pub(crate) fn play_clipboard(&mut self, id: String, cx: &mut gpui::App) {
        if let Some(track) = id.strip_prefix("spotify:track:") {
            let Some(session) = self.settings.read(cx).auth.clone() else {
                self.fail(t("Connect Spotify to play this song"));
                return;
            };

            self.clipboard.busy = true;
            let http = self.http.clone();
            let track = track.to_owned();
            self.jobs.spawn(async move {
                let result = spotify::search(&http, &session, &track)
                    .await
                    .and_then(|search| {
                        search
                            .tracks
                            .into_iter()
                            .find(|song| !song.broken)
                            .ok_or_else(|| "Spotify could not open this track".to_owned())
                    });
                Event::ClipboardSong(result)
            });
            return;
        }

        self.clipboard.busy = true;
        let video = crate::catalog::domain::id::bare(&id).to_owned();
        let youtube = self.youtube.clone();
        self.jobs.spawn(async move {
            let result = youtube.video(&video).await.map(|video| video.song());
            Event::ClipboardSong(result)
        });
    }

    pub fn dismiss_clipboard(&mut self) {
        self.clipboard.dismiss();
    }

    pub fn remember_clipboard(&mut self, text: &str) {
        self.clipboard.remember(text);
    }

    pub fn clipboard_link(&self, cx: &gpui::App) -> Option<&Link> {
        self.clipboard
            .pending
            .as_ref()
            .filter(|link| !self.clipboard_redundant(link, cx))
    }

    pub(super) fn clipboard_redundant(&self, link: &Link, cx: &gpui::App) -> bool {
        match &link.target {
            Target::Route(route) => &self.route == route,
            // Standing on the shelf it points at is not being in the room, so a
            // room line can always be read.
            Target::Room { .. } => false,
            Target::Song(id) => {
                let player = self.player.read(cx);
                player.current().is_some_and(|song| &song.id == id)
                    && (player.playing || player.loading)
            }
        }
    }
}
