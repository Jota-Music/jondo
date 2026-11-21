use gpui::{Div, InteractiveElement, Role, SharedString, Stateful, StatefulInteractiveElement};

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
