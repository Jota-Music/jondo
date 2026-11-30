use std::time::{Duration, Instant};

use crate::app::views::App;
use crate::music::app::player::resolve::repeat_name;

/// Two presses walk back; one restarts the track. The restart lands at once, so
/// the control never reads as dead while it waits for the second press, and the
/// window is the system's double click rather than a history of presses.
const BACK_WINDOW: Duration = Duration::from_millis(500);

impl App {
    pub fn toggle(&mut self, cx: &mut gpui::App) {
        if self.player.update(cx, |player, _| player.toggle()) {
            let playing = self.player.read(cx).playing;
            let action = if playing { "play" } else { "pause" };
            self.control(cx, serde_json::json!({ "action": action }));
            self.persist(cx);
            // A media key reaches this without a click to repaint the button.
            return;
        }

        let (duration, progress) = {
            let player = self.player.read(cx);
            (player.duration, player.progress)
        };
        let has_song = self.player.read(cx).current().is_some();
        if has_song {
            let start = if duration > 0.0 && progress >= duration - 0.2 {
                0.0
            } else {
                progress
            };

            if self.rooms.read(cx).live() {
                self.start_round(cx);
            } else {
                self.play_current_at(start, cx);
            }
        }
    }

    /// The OS stop control ends the track instead of pausing it: the card goes
    /// away and the next play starts from the top.
    pub fn stop(&mut self, cx: &mut gpui::App) {
        // A stream still resolving belongs to the track that was stopped: its
        // answer must not start playing after the user asked for silence.
        self.play_token += 1;
        self.player.update(cx, |player, _| {
            player.stop();
            player.progress = 0.0;
        });
        self.control(cx, serde_json::json!({ "action": "stop" }));
        self.persist(cx);
    }

    /// Stops the preview playing and resumes the main player it paused.
    pub fn stop_preview(&mut self, cx: &mut gpui::App) {
        let preview = &mut self.preview;
        self.player.update(cx, |player, _| preview.stop(player));
    }

    pub fn next(&mut self, cx: &mut gpui::App) {
        let index = {
            let player = self.player.read(cx);
            player.queue.next_index(player.repeat)
        };
        if let Some(index) = index {
            self.player.update(cx, |player, _| player.queue.at = index);
            if self.rooms.read(cx).live() {
                self.start_round(cx);
                return;
            }

            self.play_current_at(0.0, cx);
            self.persist(cx);
        }
    }

    pub fn previous(&mut self, cx: &mut gpui::App) {
        let now = Instant::now();
        let twice = self
            .back_at
            .is_some_and(|at| now.duration_since(at) <= BACK_WINDOW);
        self.back_at = (!twice).then_some(now);

        if !twice {
            self.seek(0.0, cx);
            return;
        }

        let index = {
            let player = self.player.read(cx);
            player.queue.previous_index(player.repeat)
        };
        if let Some(index) = index {
            self.player.update(cx, |player, _| player.queue.at = index);
            if self.rooms.read(cx).live() {
                self.start_round(cx);
            } else {
                self.play_current_at(0.0, cx);
            }

            self.persist(cx);
        }
    }

    pub fn seek(&mut self, seconds: f64, cx: &mut gpui::App) {
        self.player.update(cx, |player, _| player.seek(seconds));
        self.control(
            cx,
            serde_json::json!({
                "action": "seek",
                "positionMs": (seconds.max(0.0) * 1000.0).round() as i64,
            }),
        );
    }

    pub fn toggle_shuffle(&mut self, cx: &mut gpui::App) {
        let shuffle = self.player.read(cx).queue.shuffle;
        if shuffle {
            self.player
                .update(cx, |player, _| player.queue.set_shuffle(false, None));
            self.control(cx, serde_json::json!({ "action": "shuffle", "on": false }));
        } else {
            let seed = rand::random::<u32>() as u64;
            self.player.update(cx, |player, _| {
                player.queue.set_shuffle(true, Some(seed));
            });
            self.control(
                cx,
                serde_json::json!({
                    "action": "shuffle",
                    "on": true,
                    "seed": seed,
                }),
            );
        }

        self.persist(cx);
    }

    pub fn cycle_repeat(&mut self, cx: &mut gpui::App) {
        let repeat = self.player.update(cx, |player, _| {
            player.repeat = player.repeat.next();
            player.repeat
        });
        self.control(
            cx,
            serde_json::json!({
                "action": "repeat",
                "mode": repeat_name(repeat),
            }),
        );
        self.persist(cx);
    }

    pub fn set_volume(&mut self, volume: f32, cx: &mut gpui::App) {
        self.player
            .update(cx, |player, _| player.set_volume(volume, false));
    }

    pub fn toggle_mute(&mut self, cx: &mut gpui::App) {
        let (muted, volume) = {
            let player = self.player.read(cx);
            (player.muted, player.volume)
        };
        let silent = muted || volume <= 0.001;
        let volume = if volume <= 0.001 { 0.7 } else { volume };

        self.player
            .update(cx, |player, _| player.set_volume(volume, !silent));
        self.persist(cx);
    }
}
