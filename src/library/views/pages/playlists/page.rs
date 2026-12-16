use std::time::Instant;

use gpui::{AnyElement, Context, IntoElement, Window, div};
use gpui_kit::component::input::InputEvent;

use crate::shared::i18n::t;
use crate::shell::views::App;
use crate::shell::views::sheet as sheet_ui;

use crate::library::views::components::playlists::confirm::{confirm, confirm_remove};
use crate::library::views::components::playlists::create::create;
use crate::library::views::components::playlists::picker::{add, picker};
use crate::library::views::components::playlists::rename::rename;

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if let Some(at) = app.ui.closing
        && at.elapsed() >= sheet_ui::DURATION
    {
        app.ui.create_open = false;
        app.ui.rename = None;
        app.ui.confirm = None;
        app.ui.removing = None;
        app.ui.picker = None;
        app.ui.choice = None;
        app.editor = Default::default();
        app.editor_open = false;
        app.rooms_ui.confirm = None;
        app.rooms.update(cx, |rooms, _| rooms.show = false);
        app.ui.closing = None;
        // The frame that takes the sheet down is the last of its animation,
        // and an animation frame keeps the page cached. Ask for one more frame
        // without motion so the route behind the scrim paints with whatever
        // changed while it was covered.
        cx.notify();
    }

    let open = app.ui.create_open
        || app.ui.rename.is_some()
        || app.ui.confirm.is_some()
        || app.ui.removing.is_some()
        || app.ui.picker.is_some()
        || app.editor_open;
    if open {
        if app.ui.dialog_at.is_none() {
            app.ui.dialog_at = Some(Instant::now());
        }
    } else {
        app.ui.dialog_at = None;
    }

    if app.ui.create_open {
        return create(app, window, cx);
    }

    if app.ui.rename.is_some() {
        return rename(app, window, cx);
    }

    if let Some(id) = app.ui.confirm.clone() {
        return confirm(app, window, cx, &id);
    }

    if let Some((playlist, ids)) = app.ui.removing.clone() {
        return confirm_remove(app, window, cx, &playlist, ids);
    }

    if app.ui.picker.is_some() {
        return picker(app, window, cx);
    }

    if app.editor_open {
        return crate::library::views::pages::youtube::show(app, window, cx).into_any_element();
    }

    div().into_any_element()
}

pub fn wire(app: &mut App, window: &mut Window, cx: &mut Context<App>) {
    let create = app.field("create", "", t("Playlist name"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &create,
        window,
        |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                let name = this.value("create", cx);
                if !name.trim().is_empty() {
                    this.create_playlist(&name, cx);
                    this.ui.closing = Some(Instant::now());
                }

                cx.notify();
            }
        },
    ));

    let channel = app.field("channel-search", "", t("Search in channel"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &channel,
        window,
        |this, state, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.pages.channel.query = state.read(cx).value().to_string();
                cx.notify();
            }
        },
    ));

    let rename = app.field("rename", "", t("Playlist name"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &rename,
        window,
        |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some((id, _)) = this.ui.rename.clone()
            {
                let value = this.value("rename", cx);
                if !value.trim().is_empty() {
                    this.rename_playlist(&id, &value, cx);
                    this.ui.closing = Some(Instant::now());
                }

                cx.notify();
            }
        },
    ));

    let picker = app.field("picker-name", "", t("Playlist name"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &picker,
        window,
        |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                add(this, window, cx);
            }
        },
    ));
}
