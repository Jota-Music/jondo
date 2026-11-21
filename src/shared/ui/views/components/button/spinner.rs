use gpui::{IntoElement, Rgba};

use crate::shared::ui::views::design::icons;

pub fn spinner(size: f32, color: Rgba) -> impl IntoElement {
    icons::spinning(icons::LOADER, size, color)
}
