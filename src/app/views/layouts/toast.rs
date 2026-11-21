use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::app::views::App;
use crate::shared::ui::views::design::theme;

pub(super) fn toast(app: &App, narrow: bool) -> AnyElement {
    let Some(toast) = &app.toast else {
        return div().into_any_element();
    };

    let age = toast.at.elapsed().as_secs_f32();
    let alpha = if age < 0.2 {
        age / 0.2
    } else if age > 3.8 {
        ((4.0 - age) / 0.2).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let offset = if narrow {
        150.0
    } else if app.compact {
        98.0
    } else {
        18.0
    };

    let color = if toast.error {
        crate::shared::ui::views::design::theme::DANGER
    } else {
        crate::shared::ui::views::design::theme::TEXT
    };

    div()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(offset))
        .flex()
        .justify_center()
        .opacity(alpha)
        .child(
            div()
                .max_w(px(theme::CONTENT_WIDTH))
                .mx(px(16.0))
                .px(px(14.0))
                .py(px(8.0))
                .rounded(px(8.0))
                .bg(theme::SURFACE)
                .border_1()
                .border_color(if toast.error {
                    theme::DANGER
                } else {
                    theme::BORDER
                })
                .child(crate::shared::ui::views::components::text::text(
                    toast.text.clone(),
                    12.0,
                    color,
                )),
        )
        .into_any_element()
}
