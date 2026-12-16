use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::shared::i18n::t;
use crate::shared::kernel::app::clock::now_ms;
use crate::shared::ui::views::components::{button, surface, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

pub(crate) fn heading(icon: Icon, title: &str) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(icons::icon(icon, 16.0, theme::MUTED))
        .child(text::weighted(
            title.to_owned(),
            12.0,
            theme::ZINC_200,
            theme::Weight::SemiBold,
        ))
}

pub(crate) fn row(left: gpui::Div, right: impl IntoElement) -> gpui::Div {
    surface(12.0, theme::SURFACE, theme::ZINC_800)
        .p(px(12.0))
        .child(line(left, right))
}

pub(crate) fn line(left: gpui::Div, right: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(left)
        .child(right)
}

pub(crate) fn stat(label: &str, value: String, color: gpui::Rgba) -> gpui::Div {
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap(px(12.0))
        .child(text::text(label.to_owned(), 11.0, theme::FAINT))
        .child(text::numeric(value, 11.0, color))
}

/// The "Last save" row while a pass runs, so the panel says what it is doing
/// in the place the answer will land instead of growing a line.
pub(crate) fn syncing_row() -> gpui::Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(text::text(t("Last save"), 11.0, theme::FAINT))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(button::spinner(11.0, theme::MUTED))
                .child(text::text(t("Syncing…"), 11.0, theme::MUTED)),
        )
}

pub(crate) fn ago(at: i64) -> String {
    let minutes = ((now_ms() - at).max(0) / 60_000) as u64;
    if minutes < 60 {
        format!("{minutes} min")
    } else if minutes < 60 * 24 {
        format!("{} h", minutes / 60)
    } else {
        format!("{} d", minutes / (60 * 24))
    }
}

pub(crate) fn size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", (bytes as f64 / 1024.0).round() as usize)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
