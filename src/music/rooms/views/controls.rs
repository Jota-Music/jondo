use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, ParentElement, Rgba, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::{hover, narrow, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

// The room actions lay out as rows in the panel: one full-width row per
// action, an icon on the left of its label, and no pill shapes.

pub(super) fn action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Icon,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    let fill = theme::ZINC_800;
    let text_color = theme::ZINC_100;
    let mut element = div()
        .id(id)
        .h(theme::unit(40.0))
        .px(theme::unit(16.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap(theme::unit(8.0))
        .rounded(theme::unit(8.0))
        .w_full()
        .bg(fill)
        .block_mouse_except_scroll();
    if !disabled {
        element = element
            .cursor_pointer()
            .hover(move |style| style.bg(theme::ZINC_700));
    }

    element
        .when(disabled, |this| this.opacity(0.4))
        .on_click(move |event, window, cx| {
            if !disabled {
                on_click(event, window, cx);
            }
        })
        .child(icons::icon(icon, 16.0, text_color))
        .child(text::text(label, 14.0, text_color))
}

/// Two actions share one row where there is room, and stack under a finger,
/// where half a row leaves the label cramped.
pub(super) fn pair(actions: [Stateful<Div>; 2]) -> Div {
    let stacked = narrow();
    div()
        .flex()
        .gap(theme::unit(8.0))
        .when(stacked, |this| this.flex_col())
        .children(actions.map(|action| {
            let cell = div().min_w(theme::unit(0.0)).child(action);
            if stacked { cell } else { cell.flex_1() }
        }))
}

/// The shelf's own row of actions: shorter than a form button, and bordered so
/// it reads as a pair with the session one instead of as a primary action.
pub(super) fn bar(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Icon,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    hover::hover_in(
        Scope::Both,
        id,
        true,
        move |fade| {
            let color = theme::mix(theme::FAINT, theme::TEXT, fade);
            shelf(theme::SURFACE, Some(theme::BORDER))
                .child(icons::icon(icon, glyph(), color))
                .child(text::text(label.clone(), 14.0, color))
        },
        on_click,
    )
}

/// Leaving the session belongs to the shelf, next to the rooms it is playing
/// to, so it wears the danger wash wherever it sits.
pub(super) fn session(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Icon,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    let fill = theme::alpha(theme::rgb(0x7f1d1d), 0.4);
    let bright = theme::alpha(theme::rgb(0x7f1d1d), 0.6);
    hover::hover_in(
        Scope::Both,
        id,
        true,
        move |fade| {
            shelf(theme::mix(fill, bright, fade), None)
                .child(icons::icon(icon, glyph(), theme::rgb(0xfecaca)))
                .child(text::text(label.clone(), 14.0, theme::rgb(0xfecaca)))
        },
        on_click,
    )
}

/// A finger takes the larger glyph the phone gives it. It stays a step above
/// the label rather than dominating it, so the pair reads as one control.
fn glyph() -> f32 {
    if narrow() { 16.0 } else { 14.0 }
}

/// The shelf's toolbar shape, shared with the source switcher and the layout
/// toggle: compact on a pointer, a full 40 under a finger.
fn shelf(fill: Rgba, border: Option<Rgba>) -> Div {
    div()
        .h(theme::unit(if narrow() { 40.0 } else { 32.0 }))
        .px(theme::unit(12.0))
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::unit(6.0))
        .rounded(theme::unit(6.0))
        .bg(fill)
        .when_some(border, |this, color| this.border_1().border_color(color))
        .block_mouse_except_scroll()
}
