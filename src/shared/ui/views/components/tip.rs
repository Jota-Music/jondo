use gpui::{
    AnyView, App, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};

use crate::shared::ui::views::components::text;
use crate::shared::ui::views::design::theme;

/// How far below the pointer the label starts, so it never covers the glyph
/// the pointer rests on.
const GAP: f32 = 20.0;

/// A label for a control that carries no text of its own.
///
/// GPUI paints a tooltip with its top-left corner at the pointer, so a label
/// built on its own lands beside the glyph it describes. A zero-width column
/// centred on the pointer puts the box under it instead, and the height it
/// reserves above the box lets GPUI flip it over the pointer at the window
/// floor, as it does with the player bar.
pub fn tip(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let label = label.into();
    move |_, cx| {
        cx.new(|_| Tip {
            label: label.clone(),
        })
        .into()
    }
}

struct Tip {
    label: SharedString,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(0.0))
            .pt(theme::unit(GAP))
            .flex()
            .justify_center()
            .child(
                div()
                    .id("tip-label")
                    .debug_selector(|| "tip-label".to_owned())
                    .flex_none()
                    .whitespace_nowrap()
                    .px(theme::unit(8.0))
                    .py(theme::unit(4.0))
                    .rounded(theme::unit(6.0))
                    .border_1()
                    .border_color(theme::BORDER)
                    .bg(theme::ZINC_900)
                    .shadow_lg()
                    .child(text::text(self.label.clone(), 12.0, theme::ZINC_100)),
            )
    }
}

#[cfg(test)]
#[path = "tip.test.rs"]
mod tests;
