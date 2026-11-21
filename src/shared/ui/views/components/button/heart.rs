use gpui::{
    App, ElementId, ParentElement, Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::narrow;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::base::actionable;

/// The 32px heart every page header and user header uses to save or follow.
/// The lit state takes the cover's dominant colour, so the heart agrees with
/// the rest of the accent in the page.
pub fn heart(
    id: impl Into<ElementId>,
    on: bool,
    accent: Rgba,
    label: &'static str,
    toggled: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<gpui::Div> {
    // A finger needs the larger target the phone gives every toolbar button.
    let size = if narrow() { 40.0 } else { 32.0 };
    let glyph = 18.0;

    let (idle, lit) = if on {
        (accent, theme::mix(accent, theme::rgb(0xffffff), 0.35))
    } else {
        (theme::MUTED, theme::TEXT)
    };

    actionable(
        hover::hover_in(
            Scope::Both,
            id,
            true,
            move |fade| {
                div()
                    .w(px(size))
                    .h(px(size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .child(icons::icon(
                        if on { icons::HEART_FILL } else { icons::HEART },
                        glyph,
                        theme::mix(idle, lit, fade),
                    ))
            },
            on_click,
        ),
        if on { toggled } else { label }.to_owned().into(),
        true,
    )
    .tooltip(tip(if on { toggled } else { label }))
}
