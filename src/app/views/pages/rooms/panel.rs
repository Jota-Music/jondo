use std::time::Instant;

use gpui::{Context, Window};

use crate::app::views::App;
use crate::music::domain::{self as rooms, Room};

impl App {
    /// Opens the panel on the room this device is in. Joining happens from the
    /// shelf, so the form only ever names the room to save, and a leftover
    /// draft from the last visit must not reopen it.
    pub fn open_rooms(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (code, password) = {
            let rooms = self.rooms.read(cx);
            (rooms.code.clone(), rooms.password.clone())
        };
        self.rooms.update(cx, |rooms, _| {
            rooms.draft_code = code;
            rooms.draft_password = password;
        });
        self.show_rooms(window, cx);
    }

    /// A new room starts on a free code: the room exists once the listener
    /// confirms it, and Enter is that confirmation.
    pub fn create_room(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = rooms::code();
        let password = self.saved_password(&code, cx);
        self.rooms.update(cx, |rooms, _| {
            rooms.draft_code = code;
            rooms.draft_password = password;
        });
        self.show_rooms(window, cx);
    }

    fn show_rooms(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_modal();
        self.rooms.update(cx, |rooms, _| rooms.show = true);
        self.rooms_ui.focus = true;
        self.sync_room_fields(window, cx);
        self.ensure_room_statuses(cx);
    }

    /// Enter is the way out of the panel: it registers the room with the
    /// password typed for it and closes the form. Connecting is the shelf's own
    /// button, never a side effect of naming a room.
    pub fn submit_room(&mut self, cx: &mut Context<Self>) {
        let code = self.value("room-code", cx).trim().to_owned();
        if code.is_empty() || self.rooms.read(cx).relay.trim().is_empty() {
            return;
        }

        let password = self.value("room-password", cx).trim().to_owned();
        self.rooms.update(cx, |rooms, _| {
            rooms.draft_code = code.clone();
            rooms.draft_password = password;
        });
        self.commit_room_password(cx);
        if self.saved_room(&code, cx).is_none() {
            self.save_room(cx);
        }

        self.ui.closing = Some(Instant::now());
    }

    pub fn edit_room(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_room(room, cx);
        self.open_modal();
        self.rooms.update(cx, |rooms, _| rooms.show = true);
        self.rooms_ui.focus = true;
        self.sync_room_fields(window, cx);
    }

    /// The room inputs are created at boot; opening the panel writes the
    /// current draft into them instead of letting render create or edit them.
    fn sync_room_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.rooms.read(cx).draft_code.clone();
        let password = self.rooms.read(cx).draft_password.clone();
        self.set_field("room-code", &code, window, cx);
        self.set_field("room-password", &password, window, cx);
    }

    /// The panel's shortcut: the draft is entered right away and the panel
    /// closes, so the room shows up on the shelf as the one we are in, unsaved,
    /// until its own row keeps it.
    pub fn enter_room(&mut self, cx: &mut Context<Self>) {
        self.connect_room(cx);
        self.ui.closing = Some(Instant::now());
    }
}
