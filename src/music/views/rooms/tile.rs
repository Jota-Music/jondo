use gpui::prelude::FluentBuilder as _;
use gpui::{Div, IntoElement, ParentElement, Rgba, Styled, div, px};

use crate::music::cover::Covers;
use crate::music::domain::Room;
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::card::{Handlers, art, frame, group};
use super::facts::{Facts, subtitle};

/// A saved room drawn as a shelf tile: the live status sits over the artwork
/// and its actions are revealed there too.
pub(crate) fn tile(
    room: &Room,
    facts: &Facts,
    covers: &mut Covers,
    cell: f32,
    highlight: bool,
    accent: Rgba,
    handlers: &Handlers,
) -> impl IntoElement {
    let art = art(covers, facts, cell, (cell * 0.23).clamp(24.0, 48.0));
    let group = group(room);

    let remove = handlers.remove.clone();
    let save = handlers.save.clone();
    let join = handlers.join.clone();
    let leave = handlers.leave.clone();

    let line = subtitle(facts);
    frame(room, facts, highlight, accent, handlers)
        .w(px(cell))
        .h(px(cover::tile_height(cell)))
        .flex_none()
        .flex()
        .flex_col()
        .rounded(px(6.0))
        .overflow_hidden()
        .child(
            div()
                .relative()
                .child(art)
                .when(!facts.ephemeral, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(4.0))
                            .top(px(4.0))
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
                                    move |event, window, cx| remove(event, window, cx),
                                ),
                            )),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .right(px(4.0))
                        .top(px(4.0))
                        .child(reveal::show(
                            &group,
                            div()
                                .flex()
                                .gap(px(4.0))
                                .when(facts.ephemeral, |this| {
                                    this.child(reveal::button(
                                        "room-save-active",
                                        icons::BOOKMARK_PLUS,
                                        t("Save room"),
                                        16.0,
                                        theme::ZINC_300,
                                        Some(theme::black(0.7)),
                                        6.0,
                                        move |event, window, cx| save(event, window, cx),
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
                                        move |event, window, cx| leave(event, window, cx),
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
                                        move |event, window, cx| join(event, window, cx),
                                    )
                                }),
                        )),
                ),
        )
        .child(label(facts.name.clone(), line))
}

fn label(name: String, line: Option<String>) -> Div {
    div()
        .pt(px(8.0))
        .pb(px(6.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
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
