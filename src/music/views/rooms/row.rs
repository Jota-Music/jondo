use gpui::prelude::FluentBuilder as _;
use gpui::{InteractiveElement, IntoElement, ParentElement, Rgba, Styled, div, px};

use crate::music::cover::Covers;
use crate::music::domain::Room;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::card::{Handlers, art, frame, group};
use super::facts::{Facts, subtitle};

/// The height a room keeps in a list, so the shelf's rows never jump.
pub(crate) const ROW: f32 = 52.0;

/// The same room as a list row: the artwork shrinks to a thumbnail and the
/// playback line keeps the space the tile gives its second line.
pub(crate) fn row(
    room: &Room,
    facts: &Facts,
    covers: &mut Covers,
    highlight: bool,
    accent: Rgba,
    handlers: &Handlers,
) -> impl IntoElement {
    let art = art(covers, facts, 40.0, 16.0);
    let group = group(room);
    let line = subtitle(facts);

    let join = handlers.join.clone();
    let leave = handlers.leave.clone();

    frame(room, facts, highlight, accent, handlers)
        .w_full()
        .h(px(ROW))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .hover(|style| style.bg(theme::ZINC_900))
        .child(div().w(px(8.0)))
        .child(art)
        .child(div().w(px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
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
}
