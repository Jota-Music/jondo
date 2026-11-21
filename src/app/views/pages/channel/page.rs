use crate::app::Route;
use crate::app::views::App;
use crate::app::views::menu;
use crate::app::views::page;
use crate::app::views::toolbar::{self, Toolbar};
use crate::app::views::track::{actions, list, row};
use crate::music::domain::Follow;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{grid, hint, loading};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use gpui::prelude::FluentBuilder as _;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, Window, div, px};

use super::playlists::playlists;
use crate::music::views::catalog::channel::tabs::tab_button;

fn bar(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> Div {
    let id = match app.route.clone() {
        Route::Channel(id) => id,
        _ => String::new(),
    };

    // Entering a channel clears the filter, so the field that shows it has to
    // clear too; only a window can do that.
    if app.ui.channel_reset {
        app.ui.channel_reset = false;
        app.set_field("channel-search", "", window, cx);
    }

    let query = app.pages.channel.query.clone();
    let refreshing = app.catalog.read(cx).channels.loading(&id);
    toolbar::show(
        app,
        window,
        cx,
        Toolbar {
            id: "channel",
            field: "channel-search",
            placeholder: t("Search in channel"),
            query,
            refreshing,
            origin: "channel-order",
            order: app.pages.channel.order.label().to_owned(),
            items: menu::channel_order(app.pages.channel.order),
            clear: Box::new(cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.pages.channel.query.clear();
                this.set_field("channel-search", "", window, cx);
                cx.notify();
            })),
            reload: Box::new(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                this.reload_channel(&id, cx);
                cx.notify();
            })),
        },
    )
}

/// The channel before its data lands: the avatar and the name lines shimmer in
/// the header, with the follow slot already where it will stay, and the tab
/// content keeps its frame.
fn skeleton(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let header = page::pending(64.0, 32.0).child(page::pending_action(icons::icon(
        icons::HEART,
        18.0,
        theme::ZINC_700,
    )));

    let tabs = tabs(app, cx);
    let content = if app.ui.channel_tab == "playlists" {
        page::panel(loading::spinner())
    } else {
        div()
            .flex_1()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(bar(app, window, cx))
            .child(loading::rows())
            .into_any_element()
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(tabs)
                .child(content),
        )
        .into_any_element()
}

/// The switcher the channel always shows: the videos/playlists tabs and, over
/// the playlists, the list/grid toggle. The skeleton paints the same one, so
/// the real data never swaps the row out from under the pointer.
fn tabs(app: &App, cx: &mut Context<App>) -> Div {
    let tab = app.ui.channel_tab.clone();
    let grid = app.ui.channel_grid;
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        // The head above carries the 12 on a phone; the switcher matches it.
        .when(crate::shared::ui::views::components::narrow(), |row| {
            row.px(px(12.0))
        })
        .child(
            div()
                .flex()
                .flex_none()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::BORDER)
                .bg(theme::SURFACE)
                .child(tab_button(
                    "channel-tab-videos",
                    icons::CIRCLE_PLAY,
                    tab == "videos",
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.ui.channel_tab = "videos".to_owned();
                        cx.notify();
                    }),
                ))
                .child(tab_button(
                    "channel-tab-playlists",
                    icons::LIST_MUSIC,
                    tab == "playlists",
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.ui.channel_tab = "playlists".to_owned();
                        cx.notify();
                    }),
                )),
        )
        .when(tab == "playlists", |this| {
            this.child(grid::toggle(
                "channel-view",
                grid,
                32.0,
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.ui.channel_grid = true;
                    cx.notify();
                }),
                cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    this.ui.channel_grid = false;
                    cx.notify();
                }),
            ))
        })
}

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let Route::Channel(id) = app.route.clone() else {
        return div().into_any_element();
    };

    let Some(channel) = app.channel(&id, cx) else {
        if app.catalog.read(cx).channels.loading(&id) {
            return skeleton(app, window, cx);
        }

        return hint::plain(t("Channel not found")).into_any_element();
    };

    let channel_id = channel.id.clone();
    let channel_name = channel.name.clone();
    let channel_avatar = channel.avatar.clone();
    let channel_playlists = channel.playlists.clone();

    let follow = Follow::youtube(&channel_id, &channel_name, channel_avatar.clone());
    let summary = follow.clone();
    let share = channel_id.clone();
    let header = page::show(
        app,
        cx,
        page::Header {
            cover: channel_avatar.as_deref(),
            covers: &[],
            radius: 32.0,
            title: &channel_name,
            subtitle: Some("YouTube".to_owned()),
            link: None,
            save: None,
            follow: Some(follow),
            play: None,
            extra: None,
            actions: Some(Box::new(move |this: &App, _: &gpui::App| {
                actions::channel(this, &summary, &share)
            })),
        },
    );

    let toolbar = bar(app, window, cx);

    let table = app.channel_rows(&id, cx);
    let videos = page::panel(list::show(
        app,
        cx,
        list::List {
            key: format!("channel:{id}"),
            id: "channel-videos",
            table: table.clone(),
            playlist: None,
            removable: false,
            shape: row::Shape::Song,
            focus: true,
        },
    ));

    let tab = app.ui.channel_tab.clone();
    let tabs = tabs(app, cx);
    let content = if tab == "playlists" {
        playlists(app, window, cx, &channel_id, &channel_playlists)
    } else {
        div()
            .flex_1()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(toolbar)
            .child(videos)
            .into_any_element()
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(tabs)
                .child(content),
        )
        .into_any_element()
}
