use std::time::Instant;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::menu::Menu;
use crate::app::views::track::actions;
use crate::music::domain::Album;
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::{hold, hover, reveal, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

pub(super) fn open_menu(
    app: &mut App,
    cx: &mut Context<App>,
    position: gpui::Point<gpui::Pixels>,
    album: &Album,
) {
    let items = actions::album_card(app, album, cx);
    if items.is_empty() {
        return;
    }

    app.menu = Some(Menu::context(position, None, items, 0.0));
    app.notify_shell(cx);
}

/// The play control a card reveals on hover or on hold; the album it plays is
/// the card's, so only the element id changes between the tile and the row.
fn play(cx: &mut Context<App>, id: String, album: &str) -> impl IntoElement {
    let album = album.to_owned();
    reveal::button(
        id,
        icons::PLAY,
        t("Play"),
        16.0,
        theme::rgb(0xffffff),
        Some(theme::black(0.8)),
        6.0,
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            cx.stop_propagation();
            this.play_album(&album, cx);
            cx.notify();
        }),
    )
}

pub(super) fn tile(
    app: &mut App,
    cx: &mut Context<App>,
    album: &Album,
    cell: f32,
    shown: bool,
) -> AnyElement {
    let art = if shown {
        cover::art(
            &mut app.covers,
            album.cover.as_deref().unwrap_or_default(),
            cell,
            cell,
            6.0,
        )
    } else {
        cover::placeholder(cell, cell, 6.0)
    };

    let album_id = album.id.clone();
    let group = format!("artist-album-{}", album.id);
    let menu = album.clone();
    let hold_album = album.clone();
    let entity = cx.entity();
    let play = div()
        .absolute()
        .right(px(4.0))
        .top(px(4.0))
        .child(reveal::show(
            &group,
            play(cx, format!("artist-album-play-{}", album.id), &album.id),
        ));
    div()
        .id(format!("artist-album-{}", album.id))
        .group(group)
        .w(px(cell))
        .h(px(cover::tile_height(cell)))
        .flex_none()
        .flex()
        .flex_col()
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                open_menu(this, cx, event.position, &menu);
            }),
        )
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.open(Route::Album(album_id.clone()), cx);
            cx.notify();
        }))
        .child(hold::hold(move |position, _, cx| {
            entity.update(cx, |this, cx| {
                open_menu(this, cx, position, &hold_album);
            });
        }))
        .child(div().relative().child(art).child(play))
        .child(
            div()
                .pt(px(8.0))
                .pb(px(6.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(text::truncated(
                    album.name.clone(),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Medium,
                ))
                .child(text::truncated(
                    year(album),
                    12.0,
                    theme::FAINT,
                    theme::Weight::Regular,
                )),
        )
        .into_any_element()
}

pub(super) fn list_row(
    app: &mut App,
    cx: &mut Context<App>,
    album: &Album,
    shown: bool,
) -> AnyElement {
    let group = format!("artist-row-{}", album.id);
    let id = ElementId::Name(group.clone().into());
    let fade = hover::value(&id, Instant::now());
    let art = if shown {
        cover::art(
            &mut app.covers,
            album.cover.as_deref().unwrap_or_default(),
            40.0,
            40.0,
            6.0,
        )
    } else {
        cover::placeholder(40.0, 40.0, 6.0)
    };

    let album_id = album.id.clone();
    let menu = album.clone();
    let hold_album = album.clone();
    let entity = cx.entity();
    let play = reveal::show(
        &group,
        play(cx, format!("artist-row-play-{}", album.id), &album.id),
    );
    div()
        .id(id.clone())
        .group(group)
        .w_full()
        .h(px(52.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .cursor_pointer()
        .when(fade > 0.0, |this| {
            this.bg(theme::alpha(theme::ZINC_900, fade))
        })
        .on_hover(cx.listener({
            let id = id.clone();
            move |_, on: &bool, window, cx| {
                hover::track(Scope::Page, &id, *on, window, cx);
            }
        }))
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                open_menu(this, cx, event.position, &menu);
            }),
        )
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.open(Route::Album(album_id.clone()), cx);
            cx.notify();
        }))
        .child(hold::hold(move |position, _, cx| {
            entity.update(cx, |this, cx| {
                open_menu(this, cx, position, &hold_album);
            });
        }))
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
                    album.name.clone(),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Medium,
                ))
                .child(text::truncated(
                    year(album),
                    12.0,
                    theme::FAINT,
                    theme::Weight::Regular,
                )),
        )
        .child(play)
        .child(div().w(px(8.0)))
        .into_any_element()
}

fn year(album: &Album) -> String {
    if album.year > 0 {
        album.year.to_string()
    } else {
        String::new()
    }
}
