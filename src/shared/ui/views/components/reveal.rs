use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons::{self, Icon};

/// A control that stays hidden until the pointer enters its group.
pub fn show(hover: &str, inner: impl IntoElement) -> Div {
    div()
        .opacity(0.0)
        .group_hover(hover.to_owned(), |style| style.opacity(1.0))
        .child(inner)
}

/// The 32px overlay button a revealed control paints over artwork.
#[allow(clippy::too_many_arguments)]
pub fn button(
    id: impl Into<ElementId>,
    icon: Icon,
    label: &'static str,
    size: f32,
    tint: Rgba,
    background: Option<Rgba>,
    radius: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mut button = div()
        .id(id)
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
        .tooltip(tip(label));
    if let Some(background) = background {
        button = button.bg(background);
    }

    button.child(icons::icon(icon, size, tint))
}

/// A revealed control pinned to the top-left corner of a tile's artwork.
pub fn corner(hover: &str, inner: impl IntoElement) -> Div {
    div()
        .absolute()
        .left(px(4.0))
        .top(px(4.0))
        .child(show(hover, inner))
}

/// The same control on the trailing corner, where a tile keeps Play.
pub fn corner_right(hover: &str, inner: impl IntoElement) -> Div {
    div()
        .absolute()
        .right(px(4.0))
        .top(px(4.0))
        .child(show(hover, inner))
}
