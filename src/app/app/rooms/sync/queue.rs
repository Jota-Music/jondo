use crate::app::views::App;
use crate::music::app::repeat_name;
use crate::music::domain::wire;

use super::hex;

impl App {
    pub(crate) fn playback(&self, cx: &gpui::App) -> wire::Playback {
        let player = self.player.read(cx);
        let song = player.current();
        let position = player.seek_preview.unwrap_or(player.progress);
        wire::Playback {
            song_id: song.map(|song| song.id.clone()).unwrap_or_default(),
            song: song.map(wire::WireSong::from),
            youtube_id: song.and_then(|song| song.video().map(str::to_owned)),
            index: player.queue.at,
            shuffle: Some(player.queue.shuffle),
            repeat: Some(repeat_name(player.repeat).to_owned()),
            color: Some(hex(self.accent)),
            binary: Some(hex(self.binary)),
            playing: player.playing,
            position_ms: (position * 1000.0).round(),
            at: None,
            generation: None,
            epoch: None,
        }
    }

    pub(crate) fn broadcast_queue(&mut self, cx: &mut gpui::App) {
        if !self.rooms.read(cx).live() || !self.rooms.read(cx).joined {
            return;
        }

        let (songs, revision) = {
            let player = self.player.read(cx);
            (player.queue.songs.clone(), player.queue.revision)
        };
        self.rooms
            .update(cx, |rooms, _| rooms.last_queue = songs.clone());
        self.rooms
            .update(cx, |rooms, _| rooms.queue_revision = revision);
        let data = serde_json::to_string(&wire::songs(&songs)).unwrap_or_default();
        self.send(cx, serde_json::json!({ "t": "queue", "data": data }));
    }

    pub(crate) fn propagate_queue(&mut self, cx: &mut gpui::App) {
        if !self.rooms.read(cx).joined || !self.rooms.read(cx).live() {
            return;
        }

        let revision = self.player.read(cx).queue.revision;
        if revision == self.rooms.read(cx).queue_revision {
            return;
        }

        let songs = self.player.read(cx).queue.songs.clone();

        // A room that never received a queue has no base for an incremental
        // edit: the first local change has to travel whole.
        if self.rooms.read(cx).last_queue.is_empty() {
            self.broadcast_queue(cx);
            return;
        }

        // A revision can move for something the wire never carries (a video the
        // room already knows, an index jump). Re-sending the queue for one of
        // those is noise, so only a real difference travels.
        if crate::music::domain::queue::shared(&self.rooms.read(cx).last_queue, &songs) {
            self.rooms
                .update(cx, |rooms, _| rooms.queue_revision = revision);
            self.rooms.update(cx, |rooms, _| rooms.last_queue = songs);
            return;
        }

        // One added song or one resolved video travels as a control op, so a
        // peer keeps its queue object instead of rebuilding the list; anything
        // structural still travels whole and refreshes the relay's join cache.
        match crate::music::domain::queue::delta(&self.rooms.read(cx).last_queue, &songs) {
            Some(crate::music::domain::queue::Edit::Enqueue { songs, at }) => {
                self.control(
                    cx,
                    serde_json::json!({
                        "action": "enqueue",
                        "songs": wire::songs(&songs),
                        "at": at,
                    }),
                );
            }
            Some(crate::music::domain::queue::Edit::Video { id, video }) => {
                self.control(
                    cx,
                    serde_json::json!({
                        "action": "youtube",
                        "id": id,
                        "youtubeId": video,
                    }),
                );
            }
            None => {
                self.broadcast_queue(cx);
                return;
            }
        }

        self.rooms.update(cx, |rooms, _| rooms.last_queue = songs);
        self.rooms
            .update(cx, |rooms, _| rooms.queue_revision = revision);
    }

    pub(crate) fn apply_queue(&mut self, items: Vec<wire::WireSong>, cx: &mut gpui::App) {
        let songs = wire::unwrap_songs(items);
        let (current, at) = {
            let player = self.player.read(cx);
            (
                player.current().map(|song| song.id.clone()),
                player.queue.at,
            )
        };
        // A queue replacement that no longer holds the current track keeps the
        // row instead of jumping to the top.
        let index = current
            .and_then(|id| songs.iter().position(|song| song.id == id))
            .unwrap_or_else(|| at.min(songs.len().saturating_sub(1)));
        // The relay echoes the queue a member already holds: replacing it for a
        // list the room already is would only rewrite the cache and repaint.
        if crate::music::domain::queue::shared(&self.player.read(cx).queue.songs, &songs) {
            self.sync_room_queue(cx);
            return;
        }

        self.player.update(cx, |player, _| {
            player.queue.replace(songs, index);
            player.duration = player
                .current()
                .map(|song| song.duration as f64)
                .unwrap_or(0.0);
            if player.current().is_none() {
                player.stop();
            }
        });

        let (songs, revision) = {
            let player = self.player.read(cx);
            (player.queue.songs.clone(), player.queue.revision)
        };
        self.rooms.update(cx, |rooms, _| rooms.last_queue = songs);
        self.rooms
            .update(cx, |rooms, _| rooms.queue_revision = revision);
        self.library_changed(cx);
    }

    pub(super) fn sync_room_queue(&mut self, cx: &mut gpui::App) {
        let (songs, revision) = {
            let player = self.player.read(cx);
            (player.queue.songs.clone(), player.queue.revision)
        };
        self.rooms.update(cx, |rooms, _| rooms.last_queue = songs);
        self.rooms
            .update(cx, |rooms, _| rooms.queue_revision = revision);
    }
}
