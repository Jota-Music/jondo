use gpui::{App, Div, ElementId, IntoElement, ParentElement, Rgba, Styled, Window, div, px};

use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

use super::base::control;

#[allow(clippy::too_many_arguments)]
pub fn circle(
    id: impl Into<ElementId>,
    icon: Icon,
    diameter: f32,
    icon_size: f32,
    fill: Rgba,
    color: Rgba,
    enabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    circle_in(
        Scope::Both,
        id,
        icon,
        diameter,
        icon_size,
        fill,
        color,
        enabled,
        on_click,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn circle_in(
    scope: Scope,
    id: impl Into<ElementId>,
    icon: Icon,
    diameter: f32,
    icon_size: f32,
    fill: Rgba,
    color: Rgba,
    enabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    control(
        scope,
        id,
        enabled,
        icon.label().into(),
        move |fade| {
            div()
                .w(px(diameter))
                .h(px(diameter))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme::shade(fill, 1.0 + 0.08 * fade))
                .cursor_pointer()
                .child(icons::icon(icon, icon_size, color))
        },
        on_click,
    )
}

pub fn circle_spinner(diameter: f32, icon_size: f32, fill: Rgba, color: Rgba) -> Div {
    div()
        .w(px(diameter))
        .h(px(diameter))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(fill)
        .child(icons::spinning(icons::LOADER, icon_size, color))
}
