use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::ui::views::components::tip::tip;
use gpui_kit::component::input::InputState;

use crate::catalog::domain::Source;
use crate::catalog::views::cover::{brand, brand_mono};
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{button, field};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use crate::shell::views::menu::{self, Menu};
use crate::shell::{SearchType, SpotifyState};

const FIELD_HEIGHT: f32 = 40.0;
const MOBILE_FIELD_HEIGHT: f32 = 44.0;
const GAP: f32 = 8.0;
const MOBILE_GAP: f32 = 6.0;
const MOBILE_PADDING: f32 = 16.0;

pub(super) fn search_panel(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    narrow: bool,
    icon: f32,
) -> AnyElement {
    // Going back or forward restores a search without a window; the box catches
    // up here so it names the page under it.
    if let Some(query) = app.ui.search_box.take() {
        app.set_field("search", &query, window, cx);
    }

    let field = app.field("search", "", &placeholder(app), window, cx);

    let field_height = if narrow {
        MOBILE_FIELD_HEIGHT
    } else {
        FIELD_HEIGHT
    };

    let gap = if narrow { MOBILE_GAP } else { GAP };

    let toggle = source_toggle(app, cx, narrow, field_height, icon);
    let submit = submit_button(app, cx, field_height, icon);
    let row = div()
        .flex()
        .items_center()
        .gap(px(gap))
        .child(pill(app, cx, &field, field_height, icon, narrow))
        .child(submit);
    let toggle_row = div()
        .h(px(field_height))
        .rounded(px(8.0))
        .bg(theme::SURFACE)
        .border_1()
        .border_color(theme::BORDER)
        .overflow_hidden()
        .when(narrow, |row| row.self_start())
        .child(toggle);

    let inner = div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .when(narrow, |inner| inner.child(toggle_row))
        .child(row);

    div()
        .w_full()
        .flex()
        .justify_center()
        .py(px(8.0))
        .child(
            div()
                .w(px(theme::CONTENT_WIDTH))
                .max_w_full()
                .min_w_0()
                .when(narrow, |inner| inner.px(px(MOBILE_PADDING)))
                .child(inner),
        )
        .into_any_element()
}

fn source_toggle(
    app: &mut App,
    cx: &mut Context<App>,
    narrow: bool,
    height: f32,
    icon: f32,
) -> Div {
    let spotify = app.store.spotify.is_some();
    let ready = app.settings.read(cx).spotify == SpotifyState::On;
    let live = app.live_source();
    let width = if narrow { 44.0 } else { 40.0 };
    let divider = div().w(px(1.0)).h_full().bg(theme::ZINC_800);

    let mut group = div()
        .flex()
        .items_center()
        .h(px(height))
        .child(
            div()
                .id("source-youtube")
                .debug_selector(|| "source-youtube".to_owned())
                .w(px(width))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_l(px(8.0))
                .cursor_pointer()
                .when(live == Source::YouTube, |this| this.bg(theme::ZINC_800))
                .on_click(cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                    this.pages.search.source = Source::YouTube;
                    this.refresh_search_placeholder(window, cx);
                    this.notify_shell(cx);
                }))
                .child(if live == Source::YouTube {
                    brand(Source::YouTube, icon)
                } else {
                    brand_mono(Source::YouTube, icon, theme::FAINT)
                })
                .tooltip(tip(t("Search YouTube"))),
        )
        .when(spotify, |this| {
            this.child(
                div()
                    .id("source-spotify")
                    .w(px(width))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(live == Source::Spotify, |this| this.bg(theme::ZINC_800))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                        this.pages.search.source = Source::Spotify;
                        this.refresh_search_placeholder(window, cx);
                        this.notify_shell(cx);
                    }))
                    .child(if live == Source::Spotify && ready {
                        brand(Source::Spotify, icon)
                    } else {
                        brand_mono(Source::Spotify, icon, theme::FAINT)
                    })
                    .tooltip(tip(t("Search Spotify"))),
            )
        })
        .child(divider);

    if live == Source::Spotify {
        group = group.child(type_select(app, cx, narrow, height));
    }

    group
}

fn type_select(app: &mut App, cx: &mut Context<App>, narrow: bool, height: f32) -> Stateful<Div> {
    let width = 116.0;
    let open = app
        .menu
        .as_ref()
        .is_some_and(|menu| menu.from(&"search-type".into()));
    div()
        .id("search-type")
        .debug_selector(|| "search-type".to_owned())
        .w(px(width))
        .h_full()
        .relative()
        .flex()
        .items_center()
        .cursor_pointer()
        .when(open, |this| this.bg(theme::ZINC_900))
        .child(
            div()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_between()
                .pl(px(if narrow { 8.0 } else { 12.0 }))
                .pr(px(if narrow { 4.0 } else { 8.0 }))
                .child(crate::shared::ui::views::components::text::text(
                    app.pages.search.search_type.label().to_owned(),
                    14.0,
                    theme::TEXT,
                ))
                .child(icons::icon(icons::CHEVRON_DOWN, 12.0, theme::MUTED)),
        )
        .child(div().w(px(1.0)).h_full().bg(theme::ZINC_800))
        .role(gpui::Role::Button)
        .aria_expanded(open)
        .aria_label(format!(
            "{}: {}",
            t("Search type"),
            app.pages.search.search_type.label()
        ))
        .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
            menu::toggle(
                this,
                "search-type",
                Menu::choice(
                    event.position(),
                    t("Search type"),
                    menu::search_types(this.pages.search.search_type),
                ),
            );
            this.notify_shell(cx);
        }))
        .when(height > 0.0, |this| this)
}

fn pill(
    app: &mut App,
    cx: &mut Context<App>,
    field: &gpui::Entity<InputState>,
    height: f32,
    icon: f32,
    narrow: bool,
) -> Div {
    let padding = if narrow { 12.0 } else { 16.0 };
    let query = app.pages.search.query.clone();
    let mut pill = div()
        .flex_1()
        .min_w_0()
        .h(px(height))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .bg(theme::SURFACE)
        .border_1()
        .border_color(theme::BORDER)
        .when(!narrow, |this| {
            this.child(source_toggle(app, cx, narrow, height, icon))
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .px(px(padding))
                .child(field::input(field)),
        );
    if !query.is_empty() {
        pill = pill.child(div().mr(px(8.0)).child(button::icon_named(
            "search-clear",
            icons::X,
            14.0,
            theme::FAINT,
            24.0,
            true,
            t("Clear"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.pages.search.query.clear();
                if let Some(field) = this.fields.get("search").cloned() {
                    field.update(cx, |state, cx| state.set_value("", window, cx));
                }

                cx.notify();
            }),
        )));
    }

    pill
}

fn submit_button(app: &mut App, cx: &mut Context<App>, height: f32, icon: f32) -> Stateful<Div> {
    let fill = app.accent;
    let color = app.binary;
    div()
        .id("search-submit")
        .w(px(height))
        .h(px(height))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(fill)
        .cursor_pointer()
        .hover(move |style| style.bg(theme::mix(fill, theme::SURFACE, 0.25)))
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.submit_search(cx);
            cx.notify();
        }))
        .child(icons::icon(icons::SEARCH_BOLD, icon, color))
}

pub(crate) fn placeholder(app: &App) -> String {
    if app.live_source() == Source::YouTube {
        return t("Search in YouTube (videos, playlists or channels)").to_owned();
    }

    match app.pages.search.search_type {
        SearchType::Track => t("Song, artist, or Spotify link/ID...").to_owned(),
        SearchType::User => t("Spotify username or link...").to_owned(),
        kind => t("Paste a Spotify {} link, URI or ID...").replace("{}", kind.label()),
    }
}
