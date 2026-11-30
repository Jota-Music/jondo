use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, Role, SharedString, Stateful,
    StatefulInteractiveElement, Window,
};

use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;

/// A div is not a button until it says so: give it a role, a name and, when it
/// can act, a tab stop and the same Enter/Space activation a press gets.
pub(super) fn actionable(
    element: Stateful<Div>,
    label: SharedString,
    enabled: bool,
) -> Stateful<Div> {
    let element = element.role(Role::Button).aria_label(label);
    if enabled {
        element
            .focusable()
            .tab_stop(true)
            .focus_visible(|mut style| {
                style.opacity = Some(0.7);
                style
            })
    } else {
        element
    }
}

/// The end every icon button shares: the hover surface, the button role and
/// the tooltip that names it, whichever face the caller paints.
pub(super) fn control(
    scope: Scope,
    id: impl Into<ElementId>,
    enabled: bool,
    label: SharedString,
    face: impl Fn(f32) -> Div + 'static,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    actionable(
        hover::hover_in(scope, id, enabled, face, on_click),
        label.clone(),
        enabled,
    )
    .tooltip(tip(label))
}
