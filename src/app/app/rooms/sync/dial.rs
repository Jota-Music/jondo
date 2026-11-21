use std::time::Instant;

use crate::app::{Event, views::App};
use crate::music::app::relay;
use crate::music::domain::wire;
use crate::music::domain::{self as rooms, Role, Status};

use super::tagged;

impl App {
    pub(crate) fn dial(&mut self, role: Role, code: String, cx: &mut gpui::App) {
        // A song still resolving in the normal player belongs to the room that
        // is being left: its answer must not sound over the room's round.
        self.play_token += 1;
        let relay = self.rooms.read(cx).relay.trim().to_owned();
        let token = self.rooms.read(cx).token.trim().to_owned();
        let password = self.rooms.read(cx).password.clone();
        // Every dial starts from a clean session: a stale epoch, queue or
        // half-open round from the previous room must never leak into the new
        // connection.
        self.rooms.update(cx, |rooms, _| rooms.reset_session());
        self.rooms.update(cx, |rooms, _| rooms.code = code.clone());
        self.rooms.update(cx, |rooms, _| rooms.error = None);
        self.rooms.update(cx, |rooms, _| rooms.last_role = role);
        self.rooms.update(cx, |rooms, _| rooms.role = role);
        self.rooms
            .update(cx, |rooms, _| rooms.status = Status::Connecting);

        let url = match relay::ws_url(&relay, &code, role.wire()) {
            Ok(url) => url,
            Err(error) => {
                self.rooms
                    .update(cx, |rooms, _| rooms.status = Status::Idle);
                self.rooms.update(cx, |rooms, _| rooms.error = Some(error));
                return;
            }
        };

        self.rooms.update(cx, |rooms, _| rooms.connection += 1);
        self.rooms.update(cx, |rooms, _| rooms.status_at = None);
        let generation = self.rooms.read(cx).connection;
        let (outbound, commands) = tokio::sync::mpsc::unbounded_channel();
        self.rooms
            .update(cx, |rooms, _| rooms.outbound = Some(outbound));
        self.library_changed(cx);

        let emit = self.jobs.emit();
        self.jobs.run(relay::run(
            generation,
            url,
            token,
            password,
            commands,
            move |event| emit(Event::Room(Box::new(event))),
        ));
    }

    pub(crate) fn send(&self, cx: &gpui::App, value: serde_json::Value) {
        relay::send(&self.rooms.read(cx).outbound, value.to_string());
    }

    /// A round that no socket will release must not leave the loader spinning.
    pub(crate) fn halt_round(&mut self, cx: &mut gpui::App) {
        self.player.update(cx, |player, _| player.loading = false);
    }

    pub(crate) fn frame(&self, kind: &str, playback: wire::Playback) -> serde_json::Value {
        tagged(serde_json::to_value(playback).unwrap_or_default(), kind)
    }

    pub(crate) fn control(&self, cx: &mut gpui::App, value: serde_json::Value) {
        if !self.rooms.read(cx).live() {
            return;
        }

        // A control just applied locally must not be undone by the seat
        // holder's next sync sample: the room waits out the settle window.
        self.rooms
            .update(cx, |rooms, _| rooms.last_control = Instant::now());
        self.send(cx, tagged(value, "control"));
    }

    pub(crate) fn request_join(&mut self, cx: &mut gpui::App) {
        self.rooms
            .update(cx, |rooms, _| rooms.join_at = rooms::now_ms());
        self.rooms
            .update(cx, |rooms, _| rooms.join_sent = Some(Instant::now()));
        self.send(
            cx,
            serde_json::json!({ "t": "join", "at": self.rooms.read(cx).join_at }),
        );
        let _ = cx;
    }
}
