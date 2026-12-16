use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::shared::ui::views::components::{surface, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;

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

    // The tone is the glyph, never the whole box: a confirmation and a failure
    // are the same surface, so a long error still reads as this app's notice.
    let (glyph, tone) = if toast.error {
        (Icon::CircleAlert, theme::DANGER)
    } else {
        (Icon::CircleCheck, app.accent)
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
            surface(16.0, theme::SURFACE, theme::BORDER)
                .max_w(px(theme::CONTENT_WIDTH))
                .mx(px(16.0))
                .flex()
                .items_start()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(12.0))
                .child(icons::icon(glyph, 16.0, tone).mt(px(2.0)))
                .child(text::text(toast.text.clone(), 14.0, theme::ZINC_300).flex_1()),
        )
        .into_any_element()
}
