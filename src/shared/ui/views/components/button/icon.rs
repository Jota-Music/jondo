use gpui::{
    App, ElementId, IntoElement, ParentElement, Rgba, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};

use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

use super::base::actionable;

/// An icon button that carries its hover in the glyph, not a wash behind it.
pub fn icon_flat(
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    button: f32,
    enabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    icon_flat_in(
        Scope::Both,
        id,
        icon,
        size,
        color,
        button,
        enabled,
        on_click,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn icon_flat_in(
    scope: Scope,
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    button: f32,
    enabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = icon.label();
    flat(
        scope,
        id,
        icon,
        size,
        color,
        button,
        enabled,
        label.to_owned().into(),
        on_click,
    )
}

/// The same button under a name of its own, for a glyph that stands for more
/// than one action: the reset arrow is not a reload.
#[allow(clippy::too_many_arguments)]
pub fn icon_named(
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    button: f32,
    enabled: bool,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    icon_named_in(
        Scope::Both,
        id,
        icon,
        size,
        color,
        button,
        enabled,
        label,
        on_click,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn icon_named_in(
    scope: Scope,
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    button: f32,
    enabled: bool,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    flat(
        scope,
        id,
        icon,
        size,
        color,
        button,
        enabled,
        label.into(),
        on_click,
    )
}

#[allow(clippy::too_many_arguments)]
fn flat(
    scope: Scope,
    id: impl Into<ElementId>,
    icon: Icon,
    size: f32,
    color: Rgba,
    button: f32,
    enabled: bool,
    label: SharedString,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let named = label.clone();
    actionable(
        hover::hover_in(
            scope,
            id,
            enabled,
            move |fade| {
                div()
                    .w(px(button))
                    .h(px(button))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(icons::icon(
                        icon,
                        size,
                        theme::mix(color, theme::TEXT, fade),
                    ))
            },
            on_click,
        ),
        named,
        enabled,
    )
    .tooltip(tip(label.clone()))
}
