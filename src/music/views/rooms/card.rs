use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    ClickEvent, Div, InteractiveElement, IntoElement, MouseDownEvent, MouseMoveEvent,
    ParentElement, Pixels, Point, Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use crate::music::cover::Covers;
use crate::music::domain::Room;
use crate::music::views::cover;
use crate::shared::ui::views::components::hold;
use crate::shared::ui::views::design::theme;

use super::badges::status_badge;
use super::facts::Facts;

pub(crate) type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Down = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Moved = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Held = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut gpui::App)>;

/// The pointer wiring a room card needs. The app builds it and hands it in, so
/// the card lays a room out without knowing the app that owns it.
pub(crate) struct Handlers {
    pub press: Down,
    pub over: Moved,
    pub edit: Click,
    pub context: Down,
    pub hold: Held,
    pub remove: Click,
    pub save: Click,
    pub join: Click,
    pub leave: Click,
}

/// The surface every room card shares: it opens the room, drags it, and gives
/// the pointer and the finger the same menu. The card's own layout is added by
/// the caller, so a tile and a row never drift apart in behavior.
pub(crate) fn frame(
    room: &Room,
    facts: &Facts,
    highlight: bool,
    accent: Rgba,
    handlers: &Handlers,
) -> Stateful<Div> {
    let id = room.id.clone();
    let group = group(room);
    let selector = format!("room-card-{id}");
    let press = handlers.press.clone();
    let over = handlers.over.clone();
    let edit = handlers.edit.clone();
    let context = handlers.context.clone();
    let hold = handlers.hold.clone();

    div()
        .id(selector.clone())
        .debug_selector(move || selector)
        .group(group)
        .cursor_pointer()
        .when(!facts.ephemeral, |this| {
            this.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                press(event, window, cx)
            })
            .on_mouse_move(move |event, window, cx| over(event, window, cx))
        })
        .when(highlight, |this| {
            this.bg(theme::alpha(accent, 0.08))
                .border_1()
                .border_color(accent)
        })
        .on_click(move |event, window, cx| edit(event, window, cx))
        .on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
            context(event, window, cx)
        })
        .child(hold::hold(move |position, window, cx| {
            hold(position, window, cx)
        }))
}

pub(crate) fn art(covers: &mut Covers, facts: &Facts, side: f32, badge: f32) -> Div {
    let cover = if let Some(url) = &facts.cover_url {
        cover::art(covers, url, side, side, 6.0)
    } else {
        div()
            .w(px(side))
            .h(px(side))
            .flex_none()
            .rounded(px(6.0))
            .bg(theme::ZINC_900)
            .into_any_element()
    };

    div()
        .relative()
        .w(px(side))
        .h(px(side))
        .rounded(px(6.0))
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

pub(crate) fn group(room: &Room) -> String {
    format!("room-card-{}", room.id)
}
