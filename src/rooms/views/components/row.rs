use gpui::prelude::FluentBuilder as _;
use gpui::{InteractiveElement, IntoElement, ParentElement, Rgba, Styled, px};

use crate::catalog::views::adapters::cover::Covers;
use crate::catalog::views::cover;
use crate::rooms::domain::Room;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{reveal, row};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shared::ui::views::reorder::ShelfDrag;

use super::card::{Handlers, art, frame, group};
use super::facts::{Facts, subtitle};

/// The height a room keeps in a list, so the shelf's rows never jump.
pub(crate) const ROW: f32 = row::ROW;

/// The same room as a list row: the artwork shrinks to a thumbnail and the
/// playback line keeps the space the tile gives its second line.
pub(crate) fn row(
    room: &Room,
    facts: &Facts,
    covers: &mut Covers,
    drag: ShelfDrag,
    accent: Rgba,
    handlers: &Handlers,
) -> impl IntoElement {
    let art = art(covers, facts, 40.0, 16.0);
    let group = group(room);
    let line = subtitle(facts);

    let join = handlers.join.clone();
    let leave = handlers.leave.clone();

    row::frame(
        frame(room, facts, handlers),
        art,
        cover::label(facts.name.clone(), line)
            .flex_1()
            .min_w(px(0.0)),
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
                    move |event, window, cx| leave(event, window, cx),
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
                    move |event, window, cx| join(event, window, cx),
                )
            },
        )
        .mr(px(8.0)),
    )
    .when(drag == ShelfDrag::Idle, |item| {
        item.hover(|style| style.bg(theme::ZINC_900))
    })
    .map(|item| drag.row(item, accent))
}
