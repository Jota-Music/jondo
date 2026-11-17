use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};
use gpui_kit::component::input::InputEvent;

use crate::music::rooms::{self, Role, Room, Status};
use crate::shared::i18n::t;
use crate::shared::music::views::cover;
use crate::shared::ui::views::components::grid;
use crate::shared::ui::views::components::hint;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::app::{Jondo, Route};
use crate::shell::views::sheet as sheet_ui;
use crate::shell::views::shelf::{self, Shelf};

use super::ACTIVE_ROOM;
use super::card::{self, tile};
use super::confirm;
use super::controls::{bar, session};
use super::join::join_panel;

pub fn wire(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) {
    let code = app.rooms.read(cx).draft_code.clone();
    let code_field = app.field("room-code", &code, "party-42", window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &code_field,
        window,
        |app, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let next = app.value("room-code", cx);
                if next.trim() != app.rooms.read(cx).draft_code.trim() {
                    let password = app.saved_password(&next, cx);
                    app.rooms
                        .update(cx, |rooms, _| rooms.draft_password = password.clone());
                    app.set_field("room-password", &password, window, cx);
                }

                app.rooms.update(cx, |rooms, _| rooms.draft_code = next);
                cx.notify();
            }
            InputEvent::Blur => {
                let value = app.value("room-code", cx).trim().to_owned();
                app.rooms
                    .update(cx, |rooms, _| rooms.draft_code = value.clone());
                app.set_field("room-code", &value, window, cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let value = app.value("room-code", cx).trim().to_owned();
                app.rooms
                    .update(cx, |rooms, _| rooms.draft_code = value.clone());
                app.set_field("room-code", &value, window, cx);
                app.submit_room(cx);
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
        |app, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let password = app.value("room-password", cx);
                app.rooms
                    .update(cx, |rooms, _| rooms.draft_password = password);
                // A saved room keeps the password as it is typed, the way the
                // relay fields do; closing the sheet without blurring must not
                // lose it.
                app.commit_room_password(cx);
                cx.notify();
            }
            InputEvent::Blur => {
                let value = app.value("room-password", cx).trim().to_owned();
                app.rooms
                    .update(cx, |rooms, _| rooms.draft_password = value.clone());
                app.set_field("room-password", &value, window, cx);
                app.commit_room_password(cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let value = app.value("room-password", cx).trim().to_owned();
                app.rooms
                    .update(cx, |rooms, _| rooms.draft_password = value.clone());
                app.set_field("room-password", &value, window, cx);
                app.commit_room_password(cx);
                app.submit_room(cx);
                cx.notify();
            }
            _ => {}
        },
    ));
}

pub fn show(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> AnyElement {
    let relay = app.rooms.read(cx).relay.clone();
    if relay.is_empty() {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(theme::unit(6.0))
            .bg(theme::SURFACE)
            .border_1()
            .border_color(theme::BORDER)
            .child(hint::hint(
                hint::Hint {
                    icon: icons::TURNTABLE,
                    tint: theme::rgb(0xf59e0b),
                    title: t("No relay server yet"),
                    body: t(
                        "Rooms live on a relay, so you need one before you can register your own.",
                    ),
                    steps: &[
                        t("Open Settings and go to the Rooms section."),
                        t("Set the relay server address."),
                        t("Come back here and register your first room."),
                    ],
                },
                Some(hint::action(
                    "rooms-settings",
                    t("Open settings"),
                    Some(icons::SETTINGS),
                    cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                        app.open(Route::Settings, cx);
                        cx.notify();
                    }),
                )),
            ))
            .into_any_element();
    }

    if app.rooms.read(cx).token.trim().is_empty() && app.rooms.read(cx).token_required {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(theme::unit(6.0))
            .bg(theme::SURFACE)
            .border_1()
            .border_color(theme::BORDER)
            .child(hint::hint(
                hint::Hint {
                    icon: icons::TURNTABLE,
                    tint: theme::rgb(0xf59e0b),
                    title: t("Relay token required"),
                    body: t("This relay requires an auth token, so rooms stay hidden until you add one."),
                    steps: &[
                        t("Open Settings and go to the Rooms section."),
                        t("Enter the relay auth token."),
                        t("Come back here and register your first room."),
                    ],
                },
                Some(hint::action(
                    "rooms-token-settings",
                    t("Open settings"),
                    Some(icons::SETTINGS),
                    cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                        app.open(Route::Settings, cx);
                        cx.notify();
                    }),
                )),
            ))
            .into_any_element();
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
                id: ACTIVE_ROOM.to_owned(),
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
        let mut row = div().flex().items_center().gap(theme::unit(8.0)).child(bar(
            "rooms-create",
            t("New room"),
            icons::PLUS,
            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                app.create_room(window, cx);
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
                cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                    app.stop_room(cx);
                    cx.notify();
                }),
            ));
        }

        left = Some(row.into_any_element());
    }

    let count = items.len();
    let toggle = if window.viewport_size().width < theme::unit(768.0) {
        40.0
    } else {
        32.0
    };
    let view = (count > 0).then(|| {
        grid::toggle(
            "rooms-view",
            grid,
            toggle,
            cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                app.rooms_ui.grid = true;
                cx.notify();
            }),
            cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                app.rooms_ui.grid = false;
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
                        cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                            app.create_room(window, cx);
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
                card::ROW
            },
            build: Box::new(move |app, cx, index| {
                items.get(index).map(|room| {
                    if grid {
                        tile(app, cx, room, cell).into_any_element()
                    } else {
                        card::row(app, cx, room).into_any_element()
                    }
                })
            }),
        },
    )
}

pub fn overlay(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> AnyElement {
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
        |app, _, cx| {
            app.ui.closing = Some(std::time::Instant::now());
            cx.notify();
        },
        body,
    )
    .bar(app.player.read(cx).current().is_some())
    .autofocus(false)
    .show(window, cx)
}
