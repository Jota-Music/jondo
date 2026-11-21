use gpui::{
    App, ElementId, IntoElement, ParentElement, Rgba, StatefulInteractiveElement, Styled, Window,
    div, px,
};

use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

use super::base::actionable;

/// An icon that owns its square and fills it while hovered, for a button that
/// sits inside another surface: a stepper needs its own hit area to read as a
/// button, not as a glyph floating in the frame.
#[allow(clippy::too_many_arguments)]
pub fn tile(
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    surface: Rgba,
    width: f32,
    enabled: bool,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let named = label.to_owned().into();
    actionable(
        hover::hover_in(
            Scope::Both,
            id,
            enabled,
            move |fade| {
                div()
                    .w(px(width))
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(theme::mix(surface, theme::ZINC_800, fade))
                    .child(icons::icon(
                        icon,
                        size,
                        theme::mix(color, theme::TEXT, fade),
                    ))
            },
            on_click,
        )
        .active(|style| style.bg(theme::ZINC_700)),
        named,
        enabled,
    )
    .tooltip(tip(label.to_owned()))
}
