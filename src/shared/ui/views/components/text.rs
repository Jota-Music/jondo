use gpui::{Div, FontFeatures, ParentElement, Rgba, SharedString, Styled, div, px, relative};

use crate::shared::ui::views::design::theme;

const LINE: f32 = 1.2;

/// The box a body line of `size` occupies, line height included. Placeholders
/// that stand in for a line measure with it so nothing shifts when it lands.
pub fn line(size: f32) -> f32 {
    size * LINE
}

/// A single line of body text at the application type scale.
///
/// A zero minimum width lets the line shrink inside a flex row and wrap
/// instead of pushing past the container on a narrow screen.
pub fn text(value: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    div()
        .min_w(px(0.0))
        .text_size(px(size))
        .text_color(color)
        .font_family(theme::FAMILY)
        .line_height(relative(LINE))
        .child(value.into())
}

/// A label whose digits share one advance, so the value never reflows.
pub fn numeric(value: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    text(value, size, color)
        .font_features(tabular())
        .flex_shrink_0()
        .whitespace_nowrap()
}

fn tabular() -> FontFeatures {
    static FEATURES: std::sync::OnceLock<FontFeatures> = std::sync::OnceLock::new();
    FEATURES
        .get_or_init(|| FontFeatures::new([(gpui::FontFeatureTag::expect_valid(*b"tnum"), 1)]))
        .clone()
}

pub fn weighted(
    value: impl Into<SharedString>,
    size: f32,
    color: Rgba,
    weight: theme::Weight,
) -> Div {
    text(value, size, color).font_weight(weight.value())
}

/// A body line that shrinks and ends in an ellipsis instead of wrapping.
pub fn truncated(
    value: impl Into<SharedString>,
    size: f32,
    color: Rgba,
    weight: theme::Weight,
) -> Div {
    weighted(value, size, color, weight)
        .min_w(px(0.0))
        .truncate()
}

/// The two clipped lines a list row shows: a title over a subtitle, in the
/// colour and weight the row asks for.
pub fn pair(
    title: impl Into<SharedString>,
    line: impl Into<SharedString>,
    color: Rgba,
    weight: theme::Weight,
) -> Div {
    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(truncated(title, 14.0, color, weight))
        .child(truncated(line, 12.0, theme::FAINT, theme::Weight::Regular))
}
