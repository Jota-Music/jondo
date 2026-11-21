use gpui::prelude::FluentBuilder as _;
use gpui::{
    CursorStyle, Div, InteractiveElement, ParentElement, Rgba, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::music::cover::Covers;
use crate::music::domain::Playlist;
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::{hold, hover, reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::{Handlers, subtitle, title};

/// What a playlist row paints and how it is being dragged.
pub(crate) struct Props<'a> {
    pub item: &'a Playlist,
    pub shown: bool,
    pub saved: bool,
    pub draggable: bool,
    pub dragging: bool,
    pub highlight: bool,
    pub accent: Rgba,
    pub binary: Rgba,
}

pub(crate) fn show(props: Props, covers: &mut Covers, handlers: Handlers) -> Stateful<Div> {
    let item = props.item;
    let group = format!("row-{}", item.id);
    let art = if props.shown {
        cover::playlist(covers, item.cover.as_deref(), &item.covers, 40.0, 40.0, 6.0)
    } else {
        cover::placeholder(40.0, 40.0, 6.0)
    };

    let line = subtitle(item);

    let Handlers {
        play,
        save,
        open,
        press,
        over,
        context,
        hold,
        ..
    } = handlers;

    let row_id = gpui::ElementId::Name(format!("list-{group}").into());
    let fade = hover::value(&row_id, std::time::Instant::now());
    let selector = item.id.clone();
    div()
        .debug_selector(move || format!("playlist-row-{selector}"))
        .id(row_id.clone())
        .group(group.clone())
        .w_full()
        .h(px(52.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .cursor(if props.draggable && props.dragging {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::PointingHand
        })
        .when(fade > 0.0, |this| {
            this.bg(theme::alpha(theme::ZINC_900, fade))
        })
        .on_hover({
            let id = row_id.clone();
            move |on: &bool, window, cx| {
                hover::track(Scope::Page, &id, *on, window, cx);
            }
        })
        .when(props.draggable, |this| {
            this.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                press(event, window, cx)
            })
            .on_mouse_move(move |event, window, cx| over(event, window, cx))
        })
        .on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
            context(event, window, cx)
        })
        .on_click(move |event, window, cx| open(event, window, cx))
        .child(hold::hold(move |position, window, cx| {
            hold(position, window, cx)
        }))
        .when(props.highlight, |this| {
            this.border_1().border_color(props.accent)
        })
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
                    title(item),
                    14.0,
                    theme::rgb(0xffffff),
                    theme::Weight::Regular,
                ))
                .child(text::truncated(
                    line,
                    12.0,
                    theme::FAINT,
                    theme::Weight::Regular,
                )),
        )
        .when(props.saved, |this| {
            this.child(
                reveal::show(
                    &group,
                    reveal::button(
                        format!("list-save-{}", item.id),
                        icons::HEART_FILL,
                        t("Unsave"),
                        14.0,
                        props.accent,
                        None,
                        6.0,
                        {
                            let save = save.clone();
                            move |event, window, cx| save(event, window, cx)
                        },
                    ),
                )
                .mr(px(8.0)),
            )
        })
        .child(
            reveal::show(
                &group,
                reveal::button(
                    format!("list-play-{}", item.id),
                    icons::PLAY,
                    t("Play"),
                    14.0,
                    props.binary,
                    Some(props.accent),
                    16.0,
                    move |event, window, cx| play(event, window, cx),
                ),
            )
            .mr(px(8.0)),
        )
}
