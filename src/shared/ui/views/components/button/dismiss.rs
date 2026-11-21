use gpui::{
    App, Div, ElementId, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

/// The X that dismisses a top banner. Every banner carries the same one, so the
/// size, the ease and the label never drift between them.
pub fn dismiss(
    id: impl Into<ElementId>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    dismiss_in(Scope::Both, id, on_click)
}

pub fn dismiss_in(
    scope: Scope,
    id: impl Into<ElementId>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    hover::hover_in(
        scope,
        id,
        true,
        |fade| {
            div()
                .w(px(24.0))
                .h(px(24.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(icons::icon(
                    icons::X,
                    14.0,
                    theme::mix(theme::FAINT, theme::ZINC_200, fade),
                ))
        },
        on_click,
    )
    .tooltip(tip(t("Dismiss")))
}
