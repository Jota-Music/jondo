use gpui::prelude::FluentBuilder as _;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, Window, div, px};

use crate::catalog::domain::Album;
use crate::catalog::views::components::artist::tabs::tab_button;
use crate::shared::i18n::t;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;

pub(super) fn group_of(album: &Album) -> &str {
    if album.group.trim().is_empty() {
        "album"
    } else {
        album.group.trim()
    }
}

pub(super) fn groups_of(albums: &[Album]) -> Vec<String> {
    crate::catalog::domain::groups(albums)
}

pub(super) fn count_of(albums: &[Album], group: &str) -> usize {
    albums
        .iter()
        .filter(|album| group_of(album).eq_ignore_ascii_case(group))
        .count()
}

pub(super) fn selected(app: &App, groups: &[String]) -> String {
    let tab = app.ui.artist_tab.clone();
    if tab == "tracks" || groups.iter().any(|group| group == &tab) {
        tab
    } else {
        "tracks".to_owned()
    }
}

fn label(group: &str) -> &str {
    match group {
        "album" => t("Albums"),
        "single" => t("Singles"),
        "compilation" => t("Compilations"),
        "appears_on" => t("Appears on"),
        other => other,
    }
}

/// The tab grid Jota draws: two columns below 640px, six above it, where the
/// top-tracks tab and the first discography tab share the opening row.
fn tab_widths(width: f32) -> (f32, f32, f32, bool) {
    let padded = width < 768.0;
    // The row carries Jota's `px-3`, so the tabs span what is left of it.
    let column = (width - if padded { 24.0 } else { 0.0 }).min(theme::CONTENT_WIDTH);
    let gap = 8.0;
    let stacked = width < 640.0;
    let cell = ((column - gap * 5.0) / 6.0).floor();
    let pair = if stacked {
        (column - gap) * 0.5
    } else {
        cell * 3.0 + gap * 2.0
    };

    let tail = if stacked {
        (column - gap) * 0.5
    } else {
        cell * 2.0 + gap
    };

    (column, pair, tail, stacked)
}

pub(super) fn tabs(
    app: &App,
    cx: &mut Context<App>,
    window: &Window,
    id: &str,
    albums: &[Album],
    groups: &[String],
    selected: &str,
) -> Div {
    let (column, pair, tail, stacked) = tab_widths(window.viewport_size().width.as_f32());
    let gap = 8.0;
    let rest: Vec<AnyElement> = groups
        .iter()
        .enumerate()
        .map(|(position, group)| {
            let loading = !app.discography_ready(id, group, cx);
            let count = count_of(albums, group);
            let key = group.clone();
            let width = if !stacked && position == 0 {
                pair
            } else {
                tail
            };
            tab_button(
                group,
                label(group),
                selected == group.as_str(),
                loading,
                icons::DISC_3,
                (!loading).then_some(count),
                width,
                cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                    this.ui.artist_tab = key.clone();
                    this.clear_selection();
                    cx.notify();
                }),
            )
            .into_any_element()
        })
        .collect();
    let mut head = div().flex().gap(px(gap)).child(tab_button(
        "tracks",
        t("Top tracks"),
        selected == "tracks",
        false,
        icons::LIST_MUSIC,
        None,
        if stacked { column } else { pair },
        cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.ui.artist_tab = "tracks".to_owned();
            this.clear_selection();
            cx.notify();
        }),
    ));
    let mut rest = rest;
    if !stacked && !rest.is_empty() {
        head = head.child(rest.remove(0));
    }

    let per_row = if stacked { 2 } else { 3 };
    let mut layout = div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .when(window.viewport_size().width < px(768.0), |tabs| {
            tabs.px(px(12.0))
        })
        .child(head);
    while !rest.is_empty() {
        let take = per_row.min(rest.len());
        let mut row = div().flex().gap(px(gap));
        for tab in rest.drain(0..take) {
            row = row.child(tab);
        }

        layout = layout.child(row);
    }

    layout
}

#[cfg(test)]
#[path = "tabs.test.rs"]
mod tests;
