use std::time::{Duration, Instant};

use crate::app::{Event, views::App};
use crate::music::app::{parse_repeat, resolve};
use crate::music::domain::Song;
use crate::music::domain::wire;
use crate::music::domain::{self as rooms, Role};
use crate::shared::storage::links;

use super::apply_mode;

impl App {
    pub(crate) fn handle_sync(&mut self, playback: wire::Playback, cx: &mut gpui::App) {
        if !self.rooms.read(cx).live() || !self.rooms.read(cx).joined {
            return;
        }

        let (loading, seek_preview, playing, progress, current) = {
            let player = self.player.read(cx);
            (
                player.loading,
                player.seek_preview.is_some(),
                player.playing,
                player.progress,
                player
                    .current()
                    .map(|song| song.id.clone())
                    .unwrap_or_default(),
            )
        };
        if self.rooms.read(cx).pending_start || loading || seek_preview {
            return;
        }

        if self.rooms.read(cx).last_control.elapsed() < Duration::from_secs(3) {
            return;
        }

        // The mode rides in every playback feed, so a member that missed the
        // control still shows the shuffle and repeat the host is playing. It
        // lands after the settle window: a sample already in flight carries the
        // mode from before the control and would undo it here.
        self.player
            .update(cx, |player, _| apply_mode(player, &playback));

        if current != playback.song_id {
            if rooms::now_ms() - self.rooms.read(cx).join_at > 3000 {
                self.request_join(cx);
            }

            return;
        }

        if playback.playing != playing {
            self.player.update(cx, |player, _| {
                if playback.playing {
                    player.resume();
                } else {
                    player.pause();
                }
            });
        }

        let at = playback
            .at
            .unwrap_or_else(|| self.rooms.read(cx).server_now());
        let target = rooms::project(
            playback.position_ms,
            at,
            playback.playing,
            self.rooms.read(cx).server_now(),
        );
        if (target - progress).abs() > 0.3 {
            self.player.update(cx, |player, _| player.seek(target));
        }
    }

    pub(crate) fn handle_control(&mut self, control: wire::Control, cx: &mut gpui::App) {
        self.rooms
            .update(cx, |rooms, _| rooms.last_control = Instant::now());
        match control.action.as_str() {
            "play" => self.player.update(cx, |player, _| player.resume()),
            "pause" => self.player.update(cx, |player, _| player.pause()),
            "stop" => self.player.update(cx, |player, _| {
                player.stop();
                player.progress = 0.0;
            }),
            "seek" => self
                .player
                .update(cx, |player, _| player.seek(control.position_ms / 1000.0)),
            "shuffle" => {
                let shuffle = self.player.read(cx).queue.shuffle;
                let on = control.on.unwrap_or(!shuffle);
                self.player
                    .update(cx, |player, _| player.queue.set_shuffle(on, control.seed));
            }
            "repeat" => {
                if let Some(repeat) = control.mode.as_deref().and_then(parse_repeat) {
                    self.player.update(cx, |player, _| player.repeat = repeat);
                }
            }
            "enqueue" => {
                self.player.update(cx, |player, _| {
                    player
                        .queue
                        .insert(wire::unwrap_songs(control.songs), control.at)
                });
                self.sync_room_queue(cx);
                self.library_changed(cx);
            }
            "youtube" => {
                if let (Some(id), Some(video)) =
                    (control.id.as_deref(), control.youtube_id.as_deref())
                {
                    self.player
                        .update(cx, |player, _| player.queue.update_video(id, video));
                    self.sync_room_queue(cx);
                    self.library_changed(cx);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn apply_snapshot(
        &mut self,
        echo: i64,
        at: i64,
        queue: Option<Vec<wire::WireSong>>,
        state: Option<wire::Playback>,
        cx: &mut gpui::App,
    ) {
        let t3 = rooms::now_ms();
        let round_trip = (t3 - self.rooms.read(cx).join_at - (at - echo)).max(0) as u64;
        let offset = ((echo - self.rooms.read(cx).join_at) + (at - t3)) / 2;
        self.rooms
            .update(cx, |rooms, _| rooms.sample(round_trip, offset));
        self.rooms.update(cx, |rooms, _| rooms.joined = true);
        self.rooms.update(cx, |rooms, _| rooms.join_sent = None);

        if self.rooms.read(cx).role == Role::Host {
            self.broadcast_queue(cx);
        } else if let Some(queue) = queue.clone() {
            self.apply_queue(queue, cx);
        } else {
            // The room has no queue to adopt, so ours is not its base either:
            // the first local edit travels whole, the way the web client sends
            // it, instead of as an increment over a list nobody else has.
            self.rooms.update(cx, |rooms, _| rooms.last_queue.clear());
            let revision = self.player.read(cx).queue.revision;
            self.rooms
                .update(cx, |rooms, _| rooms.queue_revision = revision);
        }

        if self.rooms.read(cx).role == Role::Host && self.player.read(cx).current().is_some() {
            let empty = state
                .as_ref()
                .map(|state| state.song_id.is_empty() && state.song.is_none())
                .unwrap_or(true);
            if empty {
                let playback = self.playback(cx);
                self.send(cx, self.frame("state", playback));
                self.rooms
                    .update(cx, |rooms, _| rooms.pending_start = false);
                self.rooms
                    .update(cx, |rooms, _| rooms.round_deadline = None);
                return;
            }
        }

        let Some(state) = state else {
            if queue.is_some() {
                self.player.update(cx, |player, _| {
                    player.stop();
                    player.progress = 0.0;
                });
            }

            self.rooms
                .update(cx, |rooms, _| rooms.pending_start = false);
            self.rooms
                .update(cx, |rooms, _| rooms.round_deadline = None);
            return;
        };

        if self.rooms.read(cx).pending_start {
            return;
        }

        let song = state.song.clone().map(Song::from).or_else(|| {
            let id = state.song_id.clone();
            self.player
                .read(cx)
                .queue
                .songs
                .iter()
                .find(|song| song.id == id)
                .cloned()
        });
        let Some(song) = song else {
            self.rooms
                .update(cx, |rooms, _| rooms.pending_start = false);
            self.rooms
                .update(cx, |rooms, _| rooms.round_deadline = None);
            return;
        };

        self.player.update(cx, |player, _| {
            apply_mode(player, &state);

            // The room is playing this song, so its row is the one under the
            // playhead. A cached queue can be older than the track on air, and
            // then the announced index points at another song: the position is
            // taken from the id, and a song the list lacks is adopted.
            match player
                .queue
                .songs
                .iter()
                .position(|item| item.id == song.id)
            {
                Some(index) => player.queue.at = index,
                None => {
                    let index = state.index.min(player.queue.songs.len());
                    player.queue.insert(vec![song.clone()], index);
                    player.queue.at = index.min(player.queue.songs.len().saturating_sub(1));
                }
            }

            if let Some(video) = state.youtube_id.as_deref()
                && !video.is_empty()
            {
                player.queue.update_video(&song.id, video);
            }
        });
        // The snapshot is the room's own queue: echoing the adopted row back
        // would add it again on the member that announced it.
        self.sync_room_queue(cx);
        self.library_changed(cx);

        self.rooms.update(cx, |rooms, _| rooms.pending_start = true);
        self.rooms.update(cx, |rooms, _| {
            rooms.round_deadline = Some(Instant::now() + Duration::from_secs(8))
        });
        self.player.update(cx, |player, _| player.round());
        self.rooms.update(cx, |rooms, _| rooms.load_token += 1);
        let token = self.rooms.read(cx).load_token;
        let playing = state.playing;
        let position_ms = state.position_ms;
        let at = state.at.unwrap_or(at);
        let youtube = self.youtube.clone();
        let known = links::read(&song.id);
        self.jobs.spawn(async move {
            let (song, result) = resolve(youtube, song, known, false).await;
            Event::Room(Box::new(rooms::Event::Snapshot {
                token,
                song,
                playing,
                position_ms,
                at,
                result,
            }))
        });
    }
}
