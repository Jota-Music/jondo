use gpui::{
    App, ElementId, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::base::actionable;
use super::spinner::spinner;

/// The page reload. Same square and spinning state on every page that owns
/// one, so the control never changes place between sources.
pub fn reload(
    id: impl Into<ElementId>,
    refreshing: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    actionable(
        hover::hover_in(
            Scope::Both,
            id,
            true,
            move |fade| {
                div()
                    .w(px(40.0))
                    .h(px(40.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .child(if refreshing {
                        spinner(18.0, theme::mix(theme::MUTED, theme::TEXT, fade))
                            .into_any_element()
                    } else {
                        icons::icon(
                            icons::REFRESH_CW,
                            18.0,
                            theme::mix(theme::MUTED, theme::TEXT, fade),
                        )
                        .into_any_element()
                    })
            },
            on_click,
        ),
        t("Reload").to_owned().into(),
        true,
    )
    .tooltip(tip(t("Reload")))
}
