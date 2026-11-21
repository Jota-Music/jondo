use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, ScrollStrategy,
    Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::library::playlist;
use crate::app::views::track::{list, row};
use crate::music::domain::Channel;
use crate::music::views::cover;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::tab::{self, Tab};
use crate::shared::ui::views::components::{grid, hint, loading, panel, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let query = app.pages.search.state.query.clone();
    let videos = !app.pages.search.state.songs.empty()
        || app.pages.search.state.songs.loading
        || app.pages.search.state.songs.error.is_some();
    let playlists = !app.pages.search.state.playlists.empty()
        || app.pages.search.state.playlists.loading
        || app.pages.search.state.playlists.error.is_some();
    let channels = !app.pages.search.state.channels.empty()
        || app.pages.search.state.channels.loading
        || app.pages.search.state.channels.error.is_some();
    let tabs = [
        videos.then_some(("videos", icons::CIRCLE_PLAY)),
        playlists.then_some(("playlists", icons::LIST_MUSIC)),
        channels.then_some(("channels", icons::USER_ROUND)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();

    if !tabs.iter().any(|(id, _)| *id == app.pages.search.state.tab) {
        app.pages.search.state.tab = tabs
            .first()
            .map(|(id, _)| *id)
            .unwrap_or("videos")
            .to_owned();
    }

    let listable = matches!(
        app.pages.search.state.tab.as_str(),
        "playlists" | "channels"
    );
    let narrow = window.viewport_size().width < px(768.0);
    let mut controls = div()
        .relative()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        // The shelf bar of the same page carries 12 on a phone, so the search
        // controls match it instead of running wider than the title.
        .px(px(if narrow { 12.0 } else { 4.0 }))
        .pt(px(if narrow { 8.0 } else { 4.0 }))
        .pb(px(8.0));
    if !tabs.is_empty() {
        let mut bar = div()
            .flex()
            .flex_none()
            .gap(px(4.0))
            .p(px(4.0))
            .rounded(px(8.0))
            .bg(theme::SURFACE)
            .border_1()
            .border_color(theme::BORDER);
        for (id, icon) in &tabs {
            bar = bar.child(tab(app, cx, id, *icon));
        }

        controls = controls.child(bar);
    }

    if listable {
        controls = controls.child(grid::toggle(
            "search-view",
            !app.pages.search.state.list,
            32.0,
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.pages.search.state.list = false;
                cx.notify();
            }),
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.pages.search.state.list = true;
                cx.notify();
            }),
        ));
    }

    controls = controls.child(
        div()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .top(px(0.0))
            .bottom(px(0.0))
            .flex()
            .items_center()
            .justify_center()
            .px(px(112.0))
            .child(text::truncated(
                query,
                16.0,
                theme::TEXT,
                theme::Weight::SemiBold,
            )),
    );

    let body = match app.pages.search.state.tab.as_str() {
        "playlists" => playlists_content(app, window, cx),
        "channels" => channels_content(app, window, cx),
        _ => videos_content(app, cx),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(panel(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(controls)
                .child(body),
        ))
        .into_any_element()
}

fn tab(app: &mut App, cx: &mut Context<App>, id: &str, icon: icons::Icon) -> Stateful<Div> {
    let active = app.pages.search.state.tab == id;
    let target = id.to_owned();
    // A finger gets the same 40 the channel switcher and the shelf filters use.
    tab::icon(
        Tab {
            id: format!("search-tab-{id}").into(),
            icon,
            size: 16.0,
            active,
            height: if crate::shared::ui::views::components::narrow() {
                40.0
            } else {
                32.0
            },
            radius: 6.0,
            divider: false,
            label: None,
        },
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.pages.search.state.tab = target.clone();
            this.clear_selection();
            cx.notify();
        }),
    )
}

fn videos_content(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    if app.pages.search.state.songs.loading {
        return loading::spinner().into_any_element();
    }

    if let Some(error) = &app.pages.search.state.songs.error {
        return hint::message(text::text(error.clone(), 13.0, theme::DANGER)).into_any_element();
    }

    if app.pages.search.state.songs.empty() {
        return hint::message(text::text(t("No results"), 13.0, theme::MUTED)).into_any_element();
    }

    let table = app.search_rows();
    let scroll = app.scroll("search");
    if app.pages.search.state.scroll_top {
        scroll.scroll_to_item(0, ScrollStrategy::Top);
        app.pages.search.state.scroll_top = false;
    }

    list::show(
        app,
        cx,
        list::List {
            key: "search".to_owned(),
            id: "youtube-results",
            table: table.clone(),
            playlist: None,
            removable: false,
            shape: row::Shape::Video,
            focus: false,
        },
    )
}

fn playlists_content(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if app.pages.search.state.playlists.loading {
        return loading::spinner().into_any_element();
    }

    if let Some(error) = &app.pages.search.state.playlists.error {
        return hint::message(text::text(error.clone(), 13.0, theme::DANGER)).into_any_element();
    }

    if app.pages.search.state.playlists.empty() {
        return hint::message(text::text(t("No playlists found."), 13.0, theme::MUTED))
            .into_any_element();
    }

    let playlists = app.pages.search.state.playlists.list().to_vec();
    playlist::results(
        app,
        window,
        cx,
        "search-playlists",
        "search-playlists",
        Rc::new(playlists),
        !app.pages.search.state.list,
    )
}

fn channels_content(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if app.pages.search.state.channels.loading {
        return loading::spinner().into_any_element();
    }

    if let Some(error) = &app.pages.search.state.channels.error {
        return hint::message(text::text(error.clone(), 13.0, theme::DANGER)).into_any_element();
    }

    if app.pages.search.state.channels.empty() {
        return hint::message(text::text(t("No channels found."), 13.0, theme::MUTED))
            .into_any_element();
    }

    let channels = app.pages.search.state.channels.list().to_vec();
    let scroll = app.pane("search-channels");
    if app.pages.search.state.list {
        let rows = channels
            .iter()
            .map(|channel| channel_row(app, cx, channel).into_any_element())
            .collect();
        grid::list("search-channels", &scroll, rows)
    } else {
        let cell = grid::cell(window);
        let tiles = channels
            .iter()
            .map(|channel| channel_tile(app, cx, channel, cell).into_any_element())
            .collect();
        grid::show("search-channels", &scroll, window, tiles)
    }
}

fn channel_tile(app: &mut App, cx: &mut Context<App>, channel: &Channel, cell: f32) -> AnyElement {
    let id = channel.id.clone();
    div()
        .id(format!("search-channel-{}", channel.id))
        .w(px(cell))
        .flex_none()
        .flex()
        .flex_col()
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.open(Route::Channel(id.clone()), cx);
            cx.notify();
        }))
        .child(div().child(cover::art(
            &mut app.covers,
            channel.avatar.as_deref().unwrap_or_default(),
            cell,
            cell,
            6.0,
        )))
        .child(div().pt(px(8.0)).pb(px(6.0)).child(text::truncated(
            channel.name.clone(),
            14.0,
            theme::TEXT,
            theme::Weight::Medium,
        )))
        .into_any_element()
}

fn channel_row(app: &mut App, cx: &mut Context<App>, channel: &Channel) -> AnyElement {
    let route = Route::Channel(channel.id.clone());
    div()
        .id(format!("search-channel-row-{}", channel.id))
        .w_full()
        .h(px(52.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(|style| style.bg(theme::ZINC_900))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            this.open(route.clone(), cx);
            cx.notify();
        }))
        .child(div().w(px(8.0)))
        .child(cover::art(
            &mut app.covers,
            channel.avatar.as_deref().unwrap_or_default(),
            40.0,
            40.0,
            6.0,
        ))
        .child(div().w(px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(text::truncated(
                    channel.name.clone(),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Regular,
                ))
                .child(text::truncated(
                    "YouTube",
                    12.0,
                    theme::FAINT,
                    theme::Weight::Regular,
                )),
        )
        .child(div().w(px(8.0)))
        .into_any_element()
}
