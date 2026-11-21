use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use gpui_kit::component::input::InputEvent;

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::sheet as sheet_ui;
use crate::app::views::shelf::{self, Shelf};
use crate::music::domain::{self as rooms, Role, Room, Status};
use crate::music::views::cover;
use crate::music::views::rooms as views;
use crate::music::views::rooms::controls::{bar, session};
use crate::shared::i18n::t;
use crate::shared::ui::views::components::grid;
use crate::shared::ui::views::components::hint;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::confirm;
use super::join::join_panel;
use super::wiring;

pub fn wire(app: &mut App, window: &mut Window, cx: &mut Context<App>) {
    let code = app.rooms.read(cx).draft_code.clone();
    let code_field = app.field("room-code", &code, "party-42", window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &code_field,
        window,
        |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let next = this.value("room-code", cx);
                if next.trim() != this.rooms.read(cx).draft_code.trim() {
                    let password = this.saved_password(&next, cx);
                    this.rooms
                        .update(cx, |rooms, _| rooms.draft_password = password.clone());
                    this.set_field("room-password", &password, window, cx);
                }

                this.rooms.update(cx, |rooms, _| rooms.draft_code = next);
                cx.notify();
            }
            InputEvent::Blur => {
                let value = this.value("room-code", cx).trim().to_owned();
                this.rooms
                    .update(cx, |rooms, _| rooms.draft_code = value.clone());
                this.set_field("room-code", &value, window, cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let value = this.value("room-code", cx).trim().to_owned();
                this.rooms
                    .update(cx, |rooms, _| rooms.draft_code = value.clone());
                this.set_field("room-code", &value, window, cx);
                this.submit_room(cx);
                cx.notify();
            }
            _ => {}
        },
    ));

    let password = app.rooms.read(cx).draft_password.clone();
    let password_field = app.secret("room-password", &password, t("Room password"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &password_field,
        window,
        |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let password = this.value("room-password", cx);
                this.rooms
                    .update(cx, |rooms, _| rooms.draft_password = password);
                // A saved room keeps the password as it is typed, the way the
                // relay fields do; closing the sheet without blurring must not
                // lose it.
                this.commit_room_password(cx);
                cx.notify();
            }
            InputEvent::Blur => {
                let value = this.value("room-password", cx).trim().to_owned();
                this.rooms
                    .update(cx, |rooms, _| rooms.draft_password = value.clone());
                this.set_field("room-password", &value, window, cx);
                this.commit_room_password(cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let value = this.value("room-password", cx).trim().to_owned();
                this.rooms
                    .update(cx, |rooms, _| rooms.draft_password = value.clone());
                this.set_field("room-password", &value, window, cx);
                this.commit_room_password(cx);
                this.submit_room(cx);
                cx.notify();
            }
            _ => {}
        },
    ));
}

/// Both relay gates: the panel keeps the same frame and the hint always offers
/// the same trip to Settings, so only the words change between them.
fn gate(
    cx: &mut Context<App>,
    id: &'static str,
    title: &'static str,
    body: &'static str,
    steps: &'static [&'static str],
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .rounded(px(6.0))
        .bg(theme::SURFACE)
        .border_1()
        .border_color(theme::BORDER)
        .child(hint::hint(
            hint::Hint {
                icon: icons::TURNTABLE,
                tint: theme::rgb(0xf59e0b),
                title: t(title),
                body: t(body),
                steps,
            },
            Some(hint::action(
                id,
                t("Open settings"),
                Some(icons::SETTINGS),
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.open(Route::Settings, cx);
                    cx.notify();
                }),
            )),
        ))
        .into_any_element()
}

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let relay = app.rooms.read(cx).relay.clone();
    if relay.is_empty() {
        return gate(
            cx,
            "rooms-settings",
            "No relay server yet",
            "Rooms live on a relay, so you need one before you can register your own.",
            &[
                "Open Settings and go to the Rooms section.",
                "Set the relay server address.",
                "Come back here and register your first room.",
            ],
        );
    }

    if app.rooms.read(cx).token.trim().is_empty() && app.rooms.read(cx).token_required {
        return gate(
            cx,
            "rooms-token-settings",
            "Relay token required",
            "This relay requires an auth token, so rooms stay hidden until you add one.",
            &[
                "Open Settings and go to the Rooms section.",
                "Enter the relay auth token.",
                "Come back here and register your first room.",
            ],
        );
    }

    let relay = relay.trim().to_owned();
    let code = app.rooms.read(cx).code.clone();
    let status = app.rooms.read(cx).status;
    let active = app.rooms.read(cx).active();
    let host = app.rooms.read(cx).role == Role::Host;
    let grid = app.rooms_ui.grid;

    let current = rooms::room_id(&relay, &code);
    let mut items = app.store.rooms_ordered();
    if !code.is_empty() && status != Status::Idle && !items.iter().any(|room| room.id == current) {
        items.insert(
            0,
            Room {
                id: views::ACTIVE_ROOM.to_owned(),
                code: code.clone(),
                relay_url: relay.clone(),
                token: app.rooms.read(cx).token.trim().to_owned(),
                password: app.rooms.read(cx).password.clone(),
                name: code.clone(),
                saved_at: 0,
            },
        );
    }

    let mut left = None;

    // The hint carries the join button while the shelf is empty, so the bar only
    // appears once there are rooms; a session does not hide it either, because a
    // new room is another room to enter, not a switch.
    if !items.is_empty() {
        let mut row = div().flex().items_center().gap(px(8.0)).child(bar(
            "rooms-create",
            t("New room"),
            icons::PLUS,
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.create_room(window, cx);
                cx.notify();
            }),
        ));
        if active {
            row = row.child(session(
                "rooms-session",
                if host {
                    t("Stop session")
                } else {
                    t("Leave session")
                },
                if host { icons::UNPLUG } else { icons::LOG_OUT },
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.stop_room(cx);
                    cx.notify();
                }),
            ));
        }

        left = Some(row.into_any_element());
    }

    let count = items.len();
    let toggle = if window.viewport_size().width < px(768.0) {
        40.0
    } else {
        32.0
    };
    let view = (count > 0).then(|| {
        grid::toggle(
            "rooms-view",
            grid,
            toggle,
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.rooms_ui.grid = true;
                cx.notify();
            }),
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.rooms_ui.grid = false;
                cx.notify();
            }),
        )
        .into_any_element()
    });

    let cell = shelf::cell(window);
    shelf::show(
        app,
        window,
        cx,
        Shelf {
            key: "rooms",
            left,
            right: view,
            loading: false,
            empty: Box::new(|_, cx| {
                hint::hint(
                    hint::Hint {
                        icon: icons::TURNTABLE,
                        tint: theme::rgb(0x0ea5e9),
                        title: t("No rooms saved yet"),
                        body: t("A room is a shared queue several phones play together. Register it here and join it whenever you want."),
                        steps: &[
                            t("Tap New room: a code is suggested, or type the one you were given."),
                            t("Add its password if it has one, then save: the room is registered."),
                            t("Join it with the button on its card."),
                        ],
                    },
                    Some(hint::action(
                        "rooms-create",
                        t("New room"),
                        Some(icons::PLUS),
                        cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                            this.create_room(window, cx);
                            cx.notify();
                        }),
                    )),
                )
                .into_any_element()
            }),
            count,
            grid,
            height: if grid {
                cover::tile_height(cell)
            } else {
                views::ROW
            },
            build: Box::new(move |this, cx, index| {
                items.get(index).map(|room| {
                    let facts = {
                        let playing = this.player.read(cx).current();
                        views::facts(this.rooms.read(cx), playing, room)
                    };
                    let handlers =
                        wiring::handlers(cx, room, facts.ephemeral, facts.live || facts.connecting);
                    let highlight = this.rooms_ui.drag_to.as_deref() == Some(room.id.as_str())
                        && this.rooms_ui.drag_from.as_deref() != Some(room.id.as_str());
                    let accent = this.accent;
                    if grid {
                        views::tile(
                            room,
                            &facts,
                            &mut this.covers,
                            cell,
                            highlight,
                            accent,
                            &handlers,
                        )
                        .into_any_element()
                    } else {
                        views::row(room, &facts, &mut this.covers, highlight, accent, &handlers)
                            .into_any_element()
                    }
                })
            }),
        },
    )
}

pub fn overlay(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if app.rooms_ui.confirm.is_some() {
        return confirm::show(app, window, cx);
    }

    if !app.rooms.read(cx).show {
        return div().into_any_element();
    }

    let closing = app.ui.closing;
    let body = join_panel(app, window, cx);
    sheet_ui::Sheet::new(
        "rooms-join",
        closing,
        |this, _, cx| {
            this.ui.closing = Some(std::time::Instant::now());
            cx.notify();
        },
        body,
    )
    .bar(app.player.read(cx).current().is_some())
    .autofocus(false)
    .show(window, cx)
}
