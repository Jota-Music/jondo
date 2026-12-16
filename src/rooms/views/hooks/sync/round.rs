use crate::catalog::domain::Song;
use crate::player::app::repeat_name;
use crate::player::views::adapters::resolve;
use crate::rooms::domain::wire;
use crate::rooms::domain::{self as rooms};
use crate::settings::views::storage::links;
use crate::shell::{Event, views::App};

use super::{apply_mode, hex};

impl App {
    pub(crate) fn start_round(&mut self, cx: &mut gpui::App) {
        let Some(song) = self.player.read(cx).current().cloned() else {
            return;
        };

        // The round owns the audio from here: a stream the normal player was
        // still resolving must not start on top of it.
        self.play_token += 1;
        let generation = rooms::hex(16);
        self.rooms
            .update(cx, |rooms, _| rooms.prepare_round(generation.clone()));
        self.player.update(cx, |player, _| {
            player.error = None;
            player.round();
        });
        let (at, shuffle, repeat) = {
            let player = self.player.read(cx);
            (
                player.queue.at,
                player.queue.shuffle,
                repeat_name(player.repeat),
            )
        };
        let payload = serde_json::json!({
            "t": "prepare",
            "gen": generation,
            "epoch": self.rooms.read(cx).epoch,
            "songId": song.id,
            "song": wire::WireSong::from(&song),
            "youtubeId": song.video(),
            "index": at,
            "shuffle": shuffle,
            "repeat": repeat,
            "color": hex(self.accent),
            "binary": hex(self.binary),
        });
        self.send(cx, payload);
        self.load_round(song, generation, cx);
    }

    pub(crate) fn load_round(&mut self, song: Song, generation: String, cx: &mut gpui::App) {
        self.resolve_round(song, cx, move |token, song, result| {
            rooms::Event::Prepared {
                token,
                generation,
                song,
                result,
            }
        });
    }

    /// Loads the room's audio and hands the answer to `event` with the token
    /// that tells a late answer it is stale.
    pub(super) fn resolve_round(
        &mut self,
        song: Song,
        cx: &mut gpui::App,
        event: impl FnOnce(
            u64,
            Song,
            Result<crate::catalog::views::adapters::youtube::Stream, String>,
        ) -> rooms::Event
        + Send
        + 'static,
    ) {
        self.rooms.update(cx, |rooms, _| rooms.load_token += 1);
        let token = self.rooms.read(cx).load_token;
        let youtube = self.youtube.clone();
        let known = links::read(&song.id);
        self.jobs.spawn(async move {
            let (song, result) = resolve(youtube, song, known, false).await;
            Event::Room(Box::new(event(token, song, result)))
        });
    }

    pub(crate) fn handle_prepare(&mut self, playback: wire::Playback, cx: &mut gpui::App) {
        let Some(song) = playback.song.clone().map(Song::from) else {
            return;
        };

        self.player.update(cx, |player, _| {
            player.queue.at = playback
                .index
                .min(player.queue.songs.len().saturating_sub(1));
            apply_mode(player, &playback);

            match player
                .queue
                .songs
                .iter()
                .position(|item| item.id == song.id)
            {
                Some(index) => player.queue.at = index,
                None => {
                    let index = playback.index.min(player.queue.songs.len());
                    player.queue.insert(vec![song.clone()], index);
                    player.queue.at = index.min(player.queue.songs.len().saturating_sub(1));
                }
            }

            if let Some(video) = playback.youtube_id.as_deref() {
                player.queue.update_video(&song.id, video);
            }
        });

        // The round announced this queue; echoing it back would duplicate the
        // rows on every other member, so it counts as already shared.
        self.sync_room_queue(cx);
        self.library_changed(cx);
        let generation = playback
            .generation
            .clone()
            .filter(|generation| !generation.is_empty())
            .unwrap_or_else(|| rooms::hex(16));
        self.rooms
            .update(cx, |rooms, _| rooms.prepare_round(generation.clone()));
        self.player.update(cx, |player, _| player.round());
        self.load_round(song, generation, cx);
    }

    pub(crate) fn handle_play(
        &mut self,
        generation: String,
        epoch: String,
        at: i64,
        position_ms: f64,
        cx: &mut gpui::App,
    ) {
        if !epoch.is_empty() {
            self.rooms.update(cx, |rooms, _| rooms.epoch = epoch);
        }

        if self.rooms.read(cx).pending_gen.as_deref() != Some(generation.as_str()) {
            return;
        }

        let at = at.min(self.rooms.read(cx).server_now() + 3000);
        self.rooms.update(cx, |rooms, _| {
            rooms.release = Some(rooms::Release {
                generation,
                // A relay clock far ahead must not hold the room open, so the
                // wait is bounded.
                at,
                position_ms,
            });
        });
        self.try_release(cx);
    }

    pub(crate) fn try_release(&mut self, cx: &mut gpui::App) {
        let Some(release) = self.rooms.read(cx).release.clone() else {
            return;
        };

        if self.rooms.read(cx).prepared.as_deref() != Some(release.generation.as_str()) {
            return;
        }

        if self.rooms.read(cx).server_now() < release.at {
            return;
        }

        let target = rooms::project(
            release.position_ms,
            release.at,
            true,
            self.rooms.read(cx).server_now(),
        );
        self.player.update(cx, |player, _| {
            player.seek(target);
            player.resume();
        });
        self.rooms.update(cx, |rooms, _| rooms.clear_round());
        self.library_changed(cx);
    }
}
