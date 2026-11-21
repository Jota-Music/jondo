use gpui::prelude::FluentBuilder as _;
use gpui::{
    Div, InteractiveElement, ParentElement, Rgba, Stateful, StatefulInteractiveElement, Styled,
    div, px,
};

use crate::music::cover::Covers;
use crate::music::domain::Playlist;
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{hold, reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::{Handlers, subtitle, title};

/// What a playlist tile paints and how it is being dragged.
pub(crate) struct Props<'a> {
    pub item: &'a Playlist,
    pub width: f32,
    pub shown: bool,
    pub saved: bool,
    pub playable: bool,
    pub draggable: bool,
    pub highlight: bool,
    pub accent: Rgba,
}

pub(crate) fn tile(props: Props, covers: &mut Covers, handlers: Handlers) -> Stateful<Div> {
    let item = props.item;
    let width = props.width;
    let group = format!("tile-{}", item.id);
    let art = if props.shown {
        cover::playlist(
            covers,
            item.cover.as_deref(),
            &item.covers,
            width,
            width,
            6.0,
        )
    } else {
        cover::placeholder(width, width, 6.0)
    };

    let line = subtitle(item);

    let Handlers {
        play,
        save,
        remove,
        open,
        press,
        over,
        context,
        hold,
    } = handlers;

    let selector = item.id.clone();
    div()
        .debug_selector(move || format!("playlist-card-{selector}"))
        .id(format!("tile-{group}"))
        .group(group.clone())
        .w(px(width))
        .h(px(cover::tile_height(width)))
        .flex_none()
        .flex()
        .flex_col()
        .rounded(px(6.0))
        .overflow_hidden()
        .cursor_pointer()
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
            this.border_1()
                .border_color(props.accent)
                .bg(theme::alpha(props.accent, 0.08))
        })
        .child(
            div()
                .relative()
                .child(art)
                .child(
                    div()
                        .absolute()
                        .left(px(4.0))
                        .bottom(px(4.0))
                        .child(cover::badge(item.source, 24.0)),
                )
                .when(props.saved, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(4.0))
                            .top(px(4.0))
                            .child(reveal::show(
                                &group,
                                reveal::button(
                                    format!("shelf-save-{}", item.id),
                                    icons::HEART_FILL,
                                    t("Unsave"),
                                    14.0,
                                    props.accent,
                                    Some(theme::black(0.7)),
                                    6.0,
                                    {
                                        let save = save.clone();
                                        move |event, window, cx| save(event, window, cx)
                                    },
                                ),
                            )),
                    )
                })
                .when(item.is_local(), |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(4.0))
                            .top(px(4.0))
                            .child(reveal::show(
                                &group,
                                reveal::button(
                                    format!("shelf-remove-{}", item.id),
                                    icons::TRASH_2,
                                    t("Remove"),
                                    16.0,
                                    theme::white(0.86),
                                    Some(theme::black(0.7)),
                                    6.0,
                                    {
                                        let remove = remove.clone();
                                        move |event, window, cx| remove(event, window, cx)
                                    },
                                ),
                            )),
                    )
                })
                .when(props.playable, |this| {
                    this.child(
                        div()
                            .absolute()
                            .right(px(4.0))
                            .top(px(4.0))
                            .child(reveal::show(
                                &group,
                                reveal::button(
                                    format!("shelf-play-{}", item.id),
                                    icons::PLAY,
                                    t("Play"),
                                    16.0,
                                    theme::rgb(0xffffff),
                                    Some(theme::black(0.8)),
                                    6.0,
                                    {
                                        let play = play.clone();
                                        move |event, window, cx| play(event, window, cx)
                                    },
                                ),
                            )),
                    )
                }),
        )
        .child(
            div()
                .pt(px(8.0))
                .pb(px(6.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(text::truncated(
                    title(item),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Medium,
                ))
                .child(text::truncated(
                    line,
                    12.0,
                    theme::FAINT,
                    theme::Weight::Regular,
                )),
        )
}
