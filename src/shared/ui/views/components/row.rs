use gpui::{Div, InteractiveElement, IntoElement, ParentElement, Stateful, Styled, div, px};

use crate::shared::ui::views::design::theme;

/// The height a list row keeps, so rows never jump between lists.
pub const ROW: f32 = 52.0;

/// The geometry of a list row: the lead inset, the artwork slot and the body
/// that fills the rest. The caller paints the surface and appends its trailing
/// controls.
pub fn frame(outer: Stateful<Div>, art: impl IntoElement, body: impl IntoElement) -> Stateful<Div> {
    outer
        .w_full()
        .h(px(ROW))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .child(div().w(px(8.0)))
        .child(art)
        .child(div().w(px(12.0)))
        .child(body)
}

/// A list row with the shelf's hover wash.
pub fn list(outer: Stateful<Div>, art: impl IntoElement, body: impl IntoElement) -> Stateful<Div> {
    frame(outer, art, body).hover(|style| style.bg(theme::ZINC_900))
}
