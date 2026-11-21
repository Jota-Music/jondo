fn follow_source(follow: &Follow) -> Source {
    follow.source.unwrap_or(match follow.kind {
        FollowKind::Channel => Source::YouTube,
        _ => Source::Spotify,
    })
}

fn follow_menu(local: bool, follow: &Follow) -> Vec<Item> {
    if !local {
        return Vec::new();
    }

    vec![
        Item::new(
            icons::HEART_FILL,
            t("Unfollow"),
            Command::Follow(follow.clone()),
        )
        .on(true),
    ]
}

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::views::App;
use crate::app::views::menu::{Command, Item, Menu};
use crate::music::domain::{Follow, FollowKind, Source};
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{button, hold, reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

/// The frame both shapes share: the id its hover group answers to, the right
/// click menu, the hold menu and the click that opens the profile. The tile and
/// the row only add their own layout and children on top.
fn frame(
    app: &App,
    cx: &mut Context<App>,
    follow: &Follow,
    local: bool,
    id: String,
) -> Stateful<Div> {
    let route = app.follow_route(follow);
    let menu_follow = follow.clone();
    let hold_follow = follow.clone();
    let entity = cx.entity();
    div()
        .id(id.clone())
        .group(id)
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                let items = follow_menu(local, &menu_follow);
                if !items.is_empty() {
                    this.menu = Some(Menu::context(event.position, None, items, 0.0));
                    this.notify_shell(cx);
                }
            }),
        )
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.open(route.clone(), cx);
            cx.notify();
        }))
        .child(hold::hold(move |position, _, cx| {
            entity.update(cx, |this, cx| {
                let items = follow_menu(local, &hold_follow);
                if items.is_empty() {
                    return;
                }

                this.menu = Some(Menu::context(position, None, items, 0.0));
                this.notify_shell(cx);
            });
        }))
}

/// The name and what kind of account it is. The tile weighs the name a touch
/// heavier than the row, so the weight is the caller's.
fn label(follow: &Follow, weight: theme::Weight) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(text::truncated(
            follow.name.clone(),
            14.0,
            theme::TEXT,
            weight,
        ))
        .child(text::truncated(
            kind_label(follow.kind),
            12.0,
            theme::FAINT,
            theme::Weight::Regular,
        ))
}

pub(crate) fn follow_tile(
    app: &mut App,
    cx: &mut Context<App>,
    follow: &Follow,
    cell: f32,
    shown: bool,
) -> impl IntoElement {
    let group = format!("following-{}", follow.id);
    let local = app
        .following()
        .iter()
        .any(|item| item.id.eq_ignore_ascii_case(&follow.id));
    let follow_click = follow.clone();
    let accent = app.accent;
    let art = if shown {
        cover::art(
            &mut app.covers,
            follow.image.as_deref().unwrap_or_default(),
            cell,
            cell,
            6.0,
        )
    } else {
        cover::placeholder(cell, cell, 6.0)
    };

    frame(app, cx, follow, local, group.clone())
        .w(px(cell))
        .h(px(cover::tile_height(cell)))
        .flex()
        .flex_col()
        .flex_none()
        .child(
            div()
                .relative()
                .child(art)
                .child(
                    div()
                        .absolute()
                        .left(px(4.0))
                        .bottom(px(4.0))
                        .child(cover::badge(follow_source(follow), 24.0)),
                )
                .when(local, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(4.0))
                            .top(px(4.0))
                            .child(reveal::show(
                                &group,
                                reveal::button(
                                    format!("unfollow-{}", follow.id),
                                    icons::HEART_FILL,
                                    t("Unfollow"),
                                    14.0,
                                    accent,
                                    Some(theme::black(0.7)),
                                    6.0,
                                    cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                                        cx.stop_propagation();
                                        this.toggle_follow(&follow_click, cx);
                                        cx.notify();
                                    }),
                                ),
                            )),
                    )
                }),
        )
        .child(label(follow, theme::Weight::Medium).pt(px(8.0)).pb(px(6.0)))
}

pub(crate) fn follow_row(
    app: &mut App,
    cx: &mut Context<App>,
    follow: &Follow,
    shown: bool,
) -> impl IntoElement {
    let group = format!("following-row-{}", follow.id);
    let local = app
        .following()
        .iter()
        .any(|item| item.id.eq_ignore_ascii_case(&follow.id));
    let follow_click = follow.clone();
    let accent = app.accent;
    let art = if shown {
        cover::art(
            &mut app.covers,
            follow.image.as_deref().unwrap_or_default(),
            40.0,
            40.0,
            6.0,
        )
    } else {
        cover::placeholder(40.0, 40.0, 6.0)
    };

    frame(app, cx, follow, local, group.clone())
        .w_full()
        .h(px(52.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .hover(|style| style.bg(theme::ZINC_900))
        .child(div().w(px(8.0)))
        .child(art)
        .child(div().w(px(12.0)))
        .child(
            label(follow, theme::Weight::Regular)
                .flex_1()
                .min_w(px(0.0)),
        )
        .when(local, |this| {
            this.child(reveal::show(
                &group,
                button::icon_named(
                    format!("unfollow-row-{}", follow.id),
                    icons::HEART_FILL,
                    14.0,
                    accent,
                    32.0,
                    true,
                    t("Unfollow"),
                    cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.toggle_follow(&follow_click, cx);
                        cx.notify();
                    }),
                ),
            ))
        })
        .child(div().w(px(8.0)))
}

fn kind_label(kind: FollowKind) -> String {
    match kind {
        FollowKind::Artist => t("Artist").to_owned(),
        FollowKind::Channel => "YouTube".to_owned(),
        FollowKind::User => "Spotify".to_owned(),
    }
}
