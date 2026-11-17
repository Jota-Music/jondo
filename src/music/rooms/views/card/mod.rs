use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, ClickEvent, Context, Div, InteractiveElement, IntoElement, MouseDownEvent, MouseMoveEvent,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use crate::music::rooms::{self, Room};
use crate::shared::i18n::t;
use crate::shared::music::views::cover;
use crate::shared::ui::views::components::{hold, reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;
use crate::shell::views::menu::{Command, Item, Menu};

use super::badges::status_badge;

/// The height a room keeps in a list, so the shelf's rows never jump.
pub(super) const ROW: f32 = 52.0;

/// A saved room drawn as a shelf tile: the live status sits over the artwork
/// and its actions are revealed there too.
pub(super) fn tile(
    app: &mut Jondo,
    cx: &mut Context<Jondo>,
    room: &Room,
    cell: f32,
) -> impl IntoElement {
    let facts = inspect(app, room, cx);
    let art = art(app, &facts, cell, (cell * 0.23).clamp(24.0, 48.0));
    let group = group(room);

    let remove = remove(cx, &room.id);
    let save = save(cx);
    let join = join(cx, room);
    let leave = leave(cx);

    let line = subtitle(&facts);
    frame(app, cx, room, &facts)
        .w(theme::unit(cell))
        .h(theme::unit(cover::tile_height(cell)))
        .flex_none()
        .flex()
        .flex_col()
        .rounded(theme::unit(6.0))
        .overflow_hidden()
        .child(
            div()
                .relative()
                .child(art)
                .when(!facts.ephemeral, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(theme::unit(4.0))
                            .top(theme::unit(4.0))
                            .child(reveal::show(
                                &group,
                                reveal::button(
                                    format!("room-remove-{}", room.id),
                                    icons::TRASH_2,
                                    t("Remove"),
                                    16.0,
                                    theme::ZINC_300,
                                    Some(theme::black(0.7)),
                                    6.0,
                                    remove,
                                ),
                            )),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .right(theme::unit(4.0))
                        .top(theme::unit(4.0))
                        .child(reveal::show(
                            &group,
                            div()
                                .flex()
                                .gap(theme::unit(4.0))
                                .when(facts.ephemeral, |this| {
                                    this.child(reveal::button(
                                        "room-save-active",
                                        icons::BOOKMARK_PLUS,
                                        t("Save room"),
                                        16.0,
                                        theme::ZINC_300,
                                        Some(theme::black(0.7)),
                                        6.0,
                                        save,
                                    ))
                                })
                                .child(if facts.mine && (facts.live || facts.connecting) {
                                    reveal::button(
                                        format!("room-leave-{}", room.id),
                                        icons::LOG_OUT,
                                        t("Leave room"),
                                        16.0,
                                        theme::ZINC_300,
                                        Some(theme::black(0.7)),
                                        6.0,
                                        leave,
                                    )
                                } else {
                                    reveal::button(
                                        format!("room-connect-{}", room.id),
                                        icons::LOG_IN,
                                        t("Join this room"),
                                        16.0,
                                        theme::ZINC_300,
                                        Some(theme::black(0.7)),
                                        6.0,
                                        join,
                                    )
                                }),
                        )),
                ),
        )
        .child(label(facts.name, line))
}

/// The same room as a list row: the artwork shrinks to a thumbnail and the
/// playback line keeps the space the tile gives its second line.
pub(super) fn row(app: &mut Jondo, cx: &mut Context<Jondo>, room: &Room) -> impl IntoElement {
    let facts = inspect(app, room, cx);
    let art = art(app, &facts, 40.0, 16.0);
    let group = group(room);
    let line = subtitle(&facts);

    let join = join(cx, room);
    let leave = leave(cx);

    frame(app, cx, room, &facts)
        .w_full()
        .h(theme::unit(ROW))
        .flex()
        .items_center()
        .rounded(theme::unit(6.0))
        .hover(|style| style.bg(theme::ZINC_900))
        .child(div().w(theme::unit(8.0)))
        .child(art)
        .child(div().w(theme::unit(12.0)))
        .child(
            div()
                .flex_1()
                .min_w(theme::unit(0.0))
                .flex()
                .flex_col()
                .gap(theme::unit(2.0))
                .child(text::truncated(
                    facts.name.clone(),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Medium,
                ))
                .when_some(line, |this, line| {
                    this.child(text::truncated(
                        line,
                        12.0,
                        theme::FAINT,
                        theme::Weight::Regular,
                    ))
                }),
        )
        .child(
            reveal::show(
                &group,
                if facts.mine && (facts.live || facts.connecting) {
                    reveal::button(
                        format!("room-leave-{}", room.id),
                        icons::LOG_OUT,
                        t("Leave room"),
                        14.0,
                        theme::FAINT,
                        None,
                        6.0,
                        leave,
                    )
                } else {
                    reveal::button(
                        format!("room-connect-{}", room.id),
                        icons::LOG_IN,
                        t("Join this room"),
                        14.0,
                        theme::FAINT,
                        None,
                        6.0,
                        join,
                    )
                },
            )
            .mr(theme::unit(8.0)),
        )
}

/// What the room is playing, on the single line the shelf gives a tile: the
/// same strip a playlist card fills with its owner and count.
fn subtitle(facts: &Facts) -> Option<String> {
    match (facts.song_name.clone(), facts.artist.clone()) {
        (Some(song), Some(artist)) => Some(format!("{song} · {artist}")),
        (Some(song), None) => Some(song),
        (None, artist) => artist,
    }
}

fn room_menu(room: &Room, ephemeral: bool, connected: bool) -> Vec<Item> {
    let mut items = vec![if connected {
        Item::new(icons::LOG_OUT, t("Leave room"), Command::RoomLeave)
    } else {
        Item::new(
            icons::LOG_IN,
            t("Join this room"),
            Command::RoomConnect(room.clone()),
        )
    }];
    if ephemeral {
        items.push(Item::new(
            icons::BOOKMARK_PLUS,
            t("Save room"),
            Command::RoomSave,
        ));
    } else {
        items.push(Item::danger(
            icons::TRASH_2,
            t("Remove"),
            Command::RoomRemove(room.id.clone()),
        ));
    }

    // What is shared is the line the paste detector reads back, password
    // included: whoever receives it enters without typing either.
    items.push(Item::new(
        icons::LINK_2,
        t("Share room"),
        Command::Copy(rooms::room_link(&room.code, &room.password)),
    ));

    items
}

struct Facts {
    ephemeral: bool,
    mine: bool,
    live: bool,
    connecting: bool,
    peers: usize,
    status: crate::music::rooms::RoomStatus,
    known: bool,
    pending: bool,
    needs_password: bool,
    cover_url: Option<String>,
    song_name: Option<String>,
    artist: Option<String>,
    name: String,
}

fn inspect(app: &Jondo, room: &Room, cx: &gpui::App) -> Facts {
    let ephemeral = room.id == super::ACTIVE_ROOM;
    let mine = ephemeral
        || room.id
            == crate::music::rooms::room_id(&app.rooms.read(cx).relay, &app.rooms.read(cx).code);
    let live = mine && app.rooms.read(cx).live();
    let connecting = mine && app.rooms.read(cx).connecting();
    let peers = app.rooms.read(cx).peers;
    let status = app
        .rooms
        .read(cx)
        .statuses
        .get(&room.id)
        .cloned()
        .unwrap_or_default();
    let known = app.rooms.read(cx).statuses.contains_key(&room.id);
    let pending = app.rooms.read(cx).pending_statuses.contains(&room.id);
    let needs_password = status.locked && room.password.is_empty();

    // The room we are in already knows what it plays, so its tile paints that
    // instead of waiting for the next relay poll; every other room reads the
    // relay's cached playback.
    let local = live
        .then(|| {
            app.player.read(cx).current().map(|song| {
                (
                    song.cover.clone(),
                    song.name.clone(),
                    song.artists
                        .first()
                        .cloned()
                        .filter(|name| !name.is_empty()),
                )
            })
        })
        .flatten();
    let cached = status
        .active
        .then_some(status.state.as_ref())
        .flatten()
        .and_then(|playback| playback.song.as_ref());
    let (cover_url, song_name, artist) = match local {
        Some((cover, name, artist)) => (cover, Some(name), artist),
        None => (
            cached.and_then(|song| song.album.covers.first().cloned()),
            cached.map(|song| song.name.clone()),
            cached
                .and_then(|song| song.artists.first())
                .map(|artist| artist.name.clone())
                .filter(|name| !name.is_empty()),
        ),
    };

    let name = if room.name.is_empty() {
        room.code.clone()
    } else {
        room.name.clone()
    };

    Facts {
        ephemeral,
        mine,
        live,
        connecting,
        peers,
        status,
        known,
        pending,
        needs_password,
        cover_url,
        song_name,
        artist,
        name,
    }
}

/// The surface every room card shares: it opens the room, drags it, and gives
/// the pointer and the finger the same menu. The card's own layout is added by
/// the caller, so a tile and a row never drift apart in behavior.
fn frame(app: &Jondo, cx: &mut Context<Jondo>, room: &Room, facts: &Facts) -> Stateful<Div> {
    let id = room.id.clone();
    let group = group(room);
    let ephemeral = facts.ephemeral;
    let connected = facts.live || facts.connecting;
    let press = press(cx, &id);
    let over = over(cx, &id);
    let edit = edit(cx, room);
    let context = context(cx, room, ephemeral, connected);
    let hold_room = room.clone();
    let entity = cx.entity();
    let selector = format!("room-card-{id}");

    div()
        .id(selector.clone())
        .debug_selector(move || selector)
        .group(group)
        .cursor_pointer()
        .when(!ephemeral, |this| {
            this.on_mouse_down(gpui::MouseButton::Left, press)
                .on_mouse_move(over)
        })
        .when(
            app.rooms_ui.drag_to.as_deref() == Some(id.as_str())
                && app.rooms_ui.drag_from.as_deref() != Some(id.as_str()),
            |this| {
                this.bg(theme::alpha(app.accent, 0.08))
                    .border_1()
                    .border_color(app.accent)
            },
        )
        .on_click(edit)
        .on_mouse_down(gpui::MouseButton::Right, context)
        .child(hold::hold(move |position, _, cx| {
            entity.update(cx, |app, cx| {
                app.menu = Some(Menu::context(
                    position,
                    None,
                    room_menu(&hold_room, ephemeral, connected),
                    0.0,
                ));
                app.notify_shell(cx);
            });
        }))
}

fn art(app: &mut Jondo, facts: &Facts, side: f32, badge: f32) -> Div {
    let cover = if let Some(url) = &facts.cover_url {
        cover::art(&mut app.covers, url, side, side, 6.0)
    } else {
        div()
            .w(theme::unit(side))
            .h(theme::unit(side))
            .flex_none()
            .rounded(theme::unit(6.0))
            .bg(theme::ZINC_900)
            .into_any_element()
    };

    div()
        .relative()
        .w(theme::unit(side))
        .h(theme::unit(side))
        .rounded(theme::unit(6.0))
        .overflow_hidden()
        .child(cover)
        .when(facts.cover_url.is_some(), |this| {
            this.child(div().absolute().inset_0().bg(theme::black(0.6)))
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(status_badge(
                    &facts.status,
                    facts.live,
                    facts.connecting,
                    if facts.mine {
                        facts.peers
                    } else {
                        facts.status.members
                    },
                    facts.pending,
                    facts.needs_password,
                    facts.known,
                    badge,
                )),
        )
}

fn group(room: &Room) -> String {
    format!("room-card-{}", room.id)
}

fn press(
    cx: &Context<Jondo>,
    id: &str,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let id = id.to_owned();
    cx.listener(move |app, _: &MouseDownEvent, _, cx| {
        app.rooms_ui.pressed = Some(id.clone());
        cx.notify();
    })
}

fn over(
    cx: &Context<Jondo>,
    id: &str,
) -> impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static {
    let id = id.to_owned();
    cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            return;
        }

        let Some(from) = app.rooms_ui.pressed.clone() else {
            return;
        };

        if from == id && app.rooms_ui.drag_from.is_none() {
            return;
        }

        if app.rooms_ui.drag_from.as_deref() == Some(from.as_str())
            && app.rooms_ui.drag_to.as_deref() == Some(id.as_str())
        {
            return;
        }

        app.rooms_ui.drag_from = Some(from);
        app.rooms_ui.drag_to = Some(id.clone());
        cx.notify();
    })
}

fn edit(cx: &Context<Jondo>, room: &Room) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let target = room.clone();
    cx.listener(move |app, _: &ClickEvent, window, cx| {
        if app.rooms_ui.drag_from.is_some() {
            // The click stops the mouse up here, so the page never sees it:
            // settle the drag before swallowing the click.
            app.finish_drag(cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }

        app.edit_room(&target, window, cx);
        cx.notify();
    })
}

fn context(
    cx: &Context<Jondo>,
    room: &Room,
    ephemeral: bool,
    connected: bool,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let target = room.clone();
    cx.listener(move |app, event: &MouseDownEvent, _, cx| {
        app.menu = Some(Menu::context(
            event.position,
            None,
            room_menu(&target, ephemeral, connected),
            0.0,
        ));
        app.notify_shell(cx);
    })
}

fn remove(cx: &Context<Jondo>, id: &str) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let id = id.to_owned();
    cx.listener(move |app, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        app.open_modal();
        app.rooms_ui.confirm = Some(id.clone());
        cx.notify();
    })
}

fn save(cx: &Context<Jondo>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(|app, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        app.save_current_room(cx);
        cx.notify();
    })
}

fn join(cx: &Context<Jondo>, room: &Room) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let target = room.clone();
    cx.listener(move |app, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        app.join_room(&target, cx);
        cx.notify();
    })
}

fn leave(cx: &Context<Jondo>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(|app, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        app.stop_room(cx);
        cx.notify();
    })
}

fn label(name: String, line: Option<String>) -> Div {
    div()
        .pt(theme::unit(8.0))
        .pb(theme::unit(6.0))
        .flex()
        .flex_col()
        .gap(theme::unit(2.0))
        .child(text::truncated(
            name,
            14.0,
            theme::TEXT,
            theme::Weight::Medium,
        ))
        .when_some(line, |this, line| {
            this.child(text::truncated(
                line,
                12.0,
                theme::FAINT,
                theme::Weight::Regular,
            ))
        })
}

#[cfg(test)]
#[path = "card.test.rs"]
mod tests;
