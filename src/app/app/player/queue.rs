use crate::app::views::App;
use crate::music::app::player::resolve::external_playlist;
use crate::music::domain::{Playlist, Song};
use crate::shared::i18n::t;

impl App {
    pub fn play_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).playlists.value(id).is_none() && external_playlist(id) {
            self.pending_play = Some(id.to_owned());
            self.pending_shuffle = None;
            self.catalog
                .update(cx, |catalog, _| catalog.playlists.remove(id));
            self.ensure_playlist(id, cx);
            self.notify(t("Loading playlist"));
            return;
        }

        if let Some(playlist) = self.playlist(id, cx) {
            self.start_playlist(&playlist, cx);
        }
    }

    pub fn toggle_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.song_count(id, cx) == 0 {
            self.play_playlist(id, cx);
            return;
        }

        let table = self.playlist_table(id, cx);
        let songs: Vec<Song> = table
            .songs
            .iter()
            .filter(|song| !song.broken)
            .cloned()
            .collect();
        self.toggle_list(&songs, cx);
    }

    pub fn toggle_list(&mut self, songs: &[Song], cx: &mut gpui::App) {
        if self.player.read(cx).queue.same(songs) {
            self.toggle(cx);
            return;
        }

        self.play_list(songs.to_vec(), 0, cx);
    }

    pub fn play_album(&mut self, id: &str, cx: &mut gpui::App) {
        if let Some(album) = self.catalog.read(cx).albums.value(id).cloned() {
            if !album.tracks.is_empty() {
                self.play_list(album.tracks, 0, cx);
            }

            return;
        }

        self.pending_album = Some(id.to_owned());
        self.catalog
            .update(cx, |catalog, _| catalog.albums.remove(id));
        self.ensure_album(id, cx);
        self.notify(t("Loading"));
    }

    pub fn shuffle_playlist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).playlists.value(id).is_none() && external_playlist(id) {
            self.pending_shuffle = Some(id.to_owned());
            self.pending_play = None;
            self.catalog
                .update(cx, |catalog, _| catalog.playlists.remove(id));
            self.ensure_playlist(id, cx);
            self.notify(t("Loading playlist"));
            return;
        }

        let Some(playlist) = self.playlist(id, cx) else {
            return;
        };

        self.start_shuffle(&playlist, cx);
    }

    pub(crate) fn start_shuffle(&mut self, playlist: &Playlist, cx: &mut gpui::App) {
        if playlist.songs.is_empty() {
            self.fail(format!("{} has no songs", playlist.name));
            return;
        }

        let start = rand::random_range(0..playlist.songs.len());
        self.player.update(cx, |player, _| {
            player.queue.shuffle = true;
            player.queue.set(playlist.songs.clone(), start);
            player.stop();
            player.duration = player
                .current()
                .map(|song| song.duration as f64)
                .unwrap_or(0.0);
            player.progress = 0.0;
        });
        self.play_current(cx);
    }

    pub(crate) fn start_playlist(&mut self, playlist: &Playlist, cx: &mut gpui::App) {
        if playlist.songs.is_empty() {
            self.fail(format!("{} has no songs", playlist.name));
            return;
        }

        self.player.update(cx, |player, _| {
            player.queue.set(playlist.songs.clone(), 0);
            player.stop();
            player.duration = player
                .current()
                .map(|song| song.duration as f64)
                .unwrap_or(0.0);
            player.progress = 0.0;
        });
        self.play_current(cx);
    }

    pub fn play_list(&mut self, songs: Vec<Song>, index: usize, cx: &mut gpui::App) {
        if songs.is_empty() {
            return;
        }

        // A row of the list already in the queue restarts that track instead of
        // rebuilding the queue: with shuffle on, rebuilding would permute a
        // list that is already playing.
        let clicked = songs.get(index);
        let same = {
            let player = self.player.read(cx);
            player.queue.same(&songs)
                && clicked.is_some_and(|song| {
                    player
                        .current()
                        .is_some_and(|current| current.id == song.id)
                })
        };
        if same {
            self.play_current_at(0.0, cx);
            return;
        }

        self.player.update(cx, |player, _| {
            player.queue.set(songs, index);
            player.stop();
            player.duration = player
                .current()
                .map(|song| song.duration as f64)
                .unwrap_or(0.0);
            player.progress = 0.0;
        });
        self.play_current(cx);
    }

    pub fn play_now(&mut self, song: Song, cx: &mut gpui::App) {
        let duration = song.duration as f64;
        let replaced = self
            .player
            .update(cx, |player, _| player.queue.replace_current(song.clone()));
        if !replaced {
            self.play_list(vec![song], 0, cx);
            return;
        }

        self.player.update(cx, |player, _| {
            player.stop();
            player.duration = duration;
            player.progress = 0.0;
        });
        self.persist(cx);
        self.play_current(cx);
    }

    /// Drops a row from the queue. Losing the row that is playing would leave
    /// the engine on a song the queue no longer holds, so it moves to the row
    /// under it the way the queue's own next does.
    pub fn unqueue(&mut self, index: usize, cx: &mut gpui::App) {
        let (was_current, playing) = {
            let player = self.player.read(cx);
            (player.queue.at == index, player.playing)
        };
        let empty = self.player.update(cx, |player, _| {
            player.queue.remove(index);
            player.queue.songs.is_empty()
        });

        if empty {
            self.stop(cx);
            return;
        }

        if was_current && playing {
            // `play_current` takes the round in a room, so the shared transport
            // moves on with the row.
            self.play_current(cx);
        } else if was_current {
            self.player.update(cx, |player, _| {
                player.stop();
                player.progress = 0.0;
                player.duration = player
                    .current()
                    .map(|song| song.duration as f64)
                    .unwrap_or(0.0);
            });
        }

        self.persist(cx);
    }
}
