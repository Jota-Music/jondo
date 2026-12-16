use gpui::prelude::FluentBuilder as _;
use gpui::{IntoElement, ParentElement, Rgba, Styled, div, px};

use crate::catalog::views::adapters::cover::Covers;
use crate::catalog::views::cover;
use crate::rooms::domain::Room;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::reveal;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shared::ui::views::reorder::ShelfDrag;

use super::card::{Handlers, art, frame, group};
use super::facts::{Facts, subtitle};

/// A saved room drawn as a shelf tile: the live status sits over the artwork
/// and its actions are revealed there too.
pub(crate) fn tile(
    room: &Room,
    facts: &Facts,
    covers: &mut Covers,
    cell: f32,
    drag: ShelfDrag,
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
    frame(room, facts, handlers)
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
                    this.child(reveal::corner(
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
                    ))
                })
                .child(reveal::corner_right(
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
        )
        .child(cover::label(facts.name.clone(), line))
        .map(|item| drag.tile(item, accent))
}
