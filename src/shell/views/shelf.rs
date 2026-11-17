use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div,
};

use crate::shared::ui::views::components::{grid, loading, panel, scroll};
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;
use crate::shell::views::page;

/// The shelf's own spacing, shared by the container and the cell math so the
/// two cannot drift.
const PADDING: f32 = 12.0;
const GAP: f32 = 8.0;
/// The lane the list reserves for the scrollbar at the body's right edge. The
/// phone reserves more, so the thumb is not glued to the last column.
const GUTTER: f32 = 16.0;
const PHONE_GUTTER: f32 = 20.0;
/// How far the scrolling body reaches into the shelf's right padding, so the
/// thumb sits closer to the frame instead of floating in the inset.
const REACH: f32 = 4.0;

fn gutter_for(width: f32) -> f32 {
    if width < 768.0 { PHONE_GUTTER } else { GUTTER }
}

/// What a shelf paints while it holds nothing.
pub type Empty = Box<dyn Fn(&mut Jondo, &mut Context<Jondo>) -> AnyElement>;

/// One card, named by its index.
pub type Build = Box<dyn Fn(&mut Jondo, &mut Context<Jondo>, usize) -> Option<AnyElement>>;

/// The framed pane every collection shares: a bar of the page's own actions on
/// top, then the cards it holds. The shelf knows nothing about them, so a page
/// names its bar, builds one card from an index, and paints what it shows while
/// it holds nothing; the frame, the grid rows, the scroll and the empty body
/// live here.
pub struct Shelf {
    /// The scroll handle and element ids belong to one shelf each.
    pub key: &'static str,
    /// The actions that sit at the left of the bar, before the shelf's own.
    pub left: Option<AnyElement>,
    /// The controls that sit at the right of the bar, like the layout switch.
    pub right: Option<AnyElement>,
    pub loading: bool,
    /// What the shelf paints while it holds nothing. It is only built when it
    /// is shown, so a hint does not cost a frame on every paint of a full shelf.
    pub empty: Empty,
    pub count: usize,
    pub grid: bool,
    /// The height one card keeps, subtitle or not, so the rows never jump while
    /// content lands.
    pub height: f32,
    pub build: Build,
}

/// The square a card takes inside a shelf. The shelf's own padding, the
/// scrollbar's lane and the two gaps come off the column before it is split, so
/// the third card never runs under the scrollbar.
pub fn cell(window: &Window) -> f32 {
    cell_for(window.viewport_size().width.as_f32())
}

fn cell_for(width: f32) -> f32 {
    let narrow = width < 768.0;
    let column = width.min(theme::CONTENT_WIDTH);
    let border = if narrow { 0.0 } else { 2.0 };
    ((column - border - PADDING * 2.0 + REACH - gutter_for(width) - grid::gap_for(width) * 2.0)
        / 3.0)
        .floor()
        .max(96.0)
}

pub fn show(app: &mut Jondo, window: &Window, cx: &mut Context<Jondo>, shelf: Shelf) -> AnyElement {
    let Shelf {
        key,
        left,
        right,
        loading,
        empty,
        count,
        grid,
        height,
        build,
    } = shelf;

    let bar = (left.is_some() || right.is_some()).then(|| {
        div()
            .debug_selector(move || format!("{key}-bar"))
            .flex()
            .items_center()
            .justify_between()
            .gap(theme::unit(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::unit(8.0))
                    .children(left),
            )
            .children(right)
    });

    let body = if count == 0 {
        let content = if loading {
            loading::spinner().into_any_element()
        } else {
            empty(app, cx)
        };

        div()
            .flex_1()
            .min_h(theme::unit(0.0))
            .child(content)
            .into_any_element()
    } else {
        let handle = app.scroll(key);
        // The shelf's padding is the container's, so the rows keep only the
        // scrollbar's lane on the right.
        let rows = page::grid_at(
            cx,
            window,
            format!("{key}-scroll"),
            &handle,
            grid,
            height,
            count,
            (0.0, gutter_for(window.viewport_size().width.as_f32()), 0.0),
            build,
        );

        div()
            .debug_selector(|| "shelf-rows".to_owned())
            .relative()
            .flex_1()
            .h_full()
            .min_h(theme::unit(0.0))
            .mr(theme::unit(-REACH))
            .child(rows)
            .child(scroll::bar(key, &handle))
            .into_any_element()
    };

    // One padding and one gap for the whole shelf: the bar and the cards sit on
    // the same inset, so the first row lines up with the controls and nothing
    // has to guess where the content starts.
    let mut pane = div()
        .debug_selector(move || format!("{key}-pane"))
        .size_full()
        .flex()
        .flex_col()
        .gap(theme::unit(GAP))
        .p(theme::unit(PADDING));
    if let Some(bar) = bar {
        pane = pane.child(bar);
    }

    // The shelf is a page: it takes the whole area it is given, and the panel
    // keeps the frame while the column gives it a height to fill.
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(panel(pane.child(body)))
        .into_any_element()
}

#[cfg(test)]
#[path = "shelf.test.rs"]
mod tests;
