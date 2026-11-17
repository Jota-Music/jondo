use gpui::{
    AnyElement, App, ClickEvent, Div, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div,
};

use crate::shared::ui::views::components::tab::Tab;
use crate::shared::ui::views::components::{scroll, tab};
use crate::shared::ui::views::design::{icons, theme};

/// The inner left inset and the scrollbar gutter every framed pane keeps.
pub const LEFT: f32 = 4.0;
pub const GUTTER: f32 = 15.0;

/// The phone keeps Jota's `pl-2 pr-4`: the cards hang closer to the page edge
/// than the heads do, and the gutter carves no border because the box is gone.
pub fn left() -> f32 {
    if super::narrow() { 8.0 } else { LEFT }
}

fn left_for(width: f32) -> f32 {
    if width < 768.0 { 8.0 } else { LEFT }
}

pub fn gutter() -> f32 {
    if super::narrow() { 16.0 } else { GUTTER }
}

fn gutter_for(width: f32) -> f32 {
    if width < 768.0 { 16.0 } else { GUTTER }
}

const BORDER: f32 = 2.0;

pub fn narrow(window: &Window) -> bool {
    window.viewport_size().width < theme::unit(768.0)
}

pub fn gap(window: &Window) -> f32 {
    gap_for(window.viewport_size().width.as_f32())
}

/// The space a grid leaves between cards: 12 on the phone, 16 above it. The
/// cell math and the layout read the same number, so a card cannot spill into
/// the gap it did not account for.
pub fn gap_for(width: f32) -> f32 {
    if width < 768.0 { 12.0 } else { 16.0 }
}

/// The square a card occupies in the 672px column, once the panel border and
/// the scroll gutter are removed. Every card grid must use this size or the
/// last column wraps under the others.
pub fn cell(window: &Window) -> f32 {
    cell_in(window, 3.0, gap(window))
}

/// The same square for a grid that lays out `columns` cards per row with
/// `column_gap` between them.
pub fn cell_in(window: &Window, columns: f32, column_gap: f32) -> f32 {
    let width = window.viewport_size().width.as_f32();
    cell_for(width, columns, column_gap)
}

fn cell_for(width: f32, columns: f32, column_gap: f32) -> f32 {
    let narrow = width < 768.0;
    // The pane's own insets are subtracted below, so the column is the page.
    let column = width.min(theme::CONTENT_WIDTH);
    let border = if narrow { 0.0 } else { BORDER };
    ((column - left_for(width) - gutter_for(width) - border - column_gap * (columns - 1.0))
        / columns)
        .floor()
        .max(96.0)
}

pub fn show(
    id: &'static str,
    scroll: &ScrollHandle,
    window: &Window,
    tiles: Vec<AnyElement>,
) -> AnyElement {
    show_at(id, scroll, gap(window), tiles)
}

pub fn show_at(
    id: &'static str,
    scroll: &ScrollHandle,
    column_gap: f32,
    tiles: Vec<AnyElement>,
) -> AnyElement {
    pane(
        id,
        scroll,
        div()
            .flex()
            .flex_wrap()
            .gap(theme::unit(column_gap))
            .children(tiles)
            .into_any_element(),
    )
}

pub fn list(id: &'static str, scroll: &ScrollHandle, rows: Vec<AnyElement>) -> AnyElement {
    pane(
        id,
        scroll,
        div().flex().flex_col().children(rows).into_any_element(),
    )
}

/// One row of a card list: the cards side by side while the grid is on, or the
/// single card a list row shows. Every card grid lays its rows out this way, so
/// the height that keeps a list row in place is decided here.
pub fn row(cards: Vec<AnyElement>, grid: bool, gap: f32, height: f32) -> AnyElement {
    if grid {
        div()
            .flex()
            .items_start()
            .gap(theme::unit(gap))
            .h(theme::unit(height))
            .children(cards)
            .into_any_element()
    } else {
        cards
            .into_iter()
            .next()
            .unwrap_or_else(|| div().h(theme::unit(height)).into_any_element())
    }
}

pub fn toggle(
    id: &'static str,
    grid: bool,
    height: f32,
    on_grid: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_list: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let mut toggle = div()
        .flex()
        .rounded(theme::unit(6.0))
        .border_1()
        .border_color(theme::BORDER)
        .bg(theme::SURFACE);
    toggle = toggle.child(tab::icon(
        Tab {
            id: format!("{id}-grid").into(),
            icon: icons::LAYOUT_GRID,
            size: 14.0,
            active: grid,
            height,
            radius: 0.0,
            divider: false,
            label: None,
        },
        on_grid,
    ));
    toggle.child(tab::icon(
        Tab {
            id: format!("{id}-list").into(),
            icon: icons::LIST,
            size: 14.0,
            active: !grid,
            height,
            radius: 0.0,
            divider: true,
            label: None,
        },
        on_list,
    ))
}

fn pane(id: &'static str, scroll: &ScrollHandle, body: AnyElement) -> AnyElement {
    div()
        .relative()
        .flex_1()
        .h_full()
        .min_h(theme::unit(0.0))
        .child(
            div()
                .id(id)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .pl(theme::unit(left()))
                .pr(theme::unit(gutter()))
                .pb(theme::unit(if super::narrow() { 16.0 } else { 12.0 }))
                .child(body),
        )
        .child(scroll::bar(id, scroll))
        .into_any_element()
}

#[cfg(test)]
#[path = "grid.test.rs"]
mod tests;
