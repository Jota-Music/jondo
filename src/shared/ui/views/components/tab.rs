use gpui::prelude::FluentBuilder as _;
use gpui::{
    ClickEvent, Div, ElementId, IntoElement, ParentElement, Stateful, StatefulInteractiveElement,
    Styled, Window, div,
};

use crate::shared::music::domain::Source;
use crate::shared::music::views::cover::brand_mono;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;

/// A square toolbar tab: a glyph, its active wash and its hover fade. The shelf
/// filters, the channel switcher and the search tabs are the same control, so
/// they change together here.
pub struct Tab {
    pub id: ElementId,
    pub icon: Icon,
    pub size: f32,
    pub active: bool,
    pub height: f32,
    pub radius: f32,
    pub divider: bool,
    /// Overrides the glyph's own name for a tab the icon alone cannot name.
    pub label: Option<&'static str>,
}

pub fn icon(
    tab: Tab,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let Tab {
        id,
        icon,
        size,
        active,
        height,
        radius,
        divider,
        label,
    } = tab;
    let brand = match icon {
        Icon::YouTube => Some(Source::YouTube),
        Icon::Spotify => Some(Source::Spotify),
        _ => None,
    };

    let label = label.unwrap_or_else(|| icon.label());
    hover::hover_in(
        Scope::Page,
        id,
        true,
        move |fade| {
            let color = if active {
                theme::rgb(0xffffff)
            } else {
                theme::mix(theme::FAINT, theme::rgb(0xffffff), fade)
            };
            div()
                .relative()
                .w(theme::unit(if height > 32.0 { 40.0 } else { 32.0 }))
                .h(theme::unit(height))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::unit(radius))
                .when(active, |this| this.bg(theme::ZINC_800))
                .when(divider, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(theme::unit(0.0))
                            .top(theme::unit(0.0))
                            .bottom(theme::unit(0.0))
                            .w(theme::unit(1.0))
                            .bg(theme::BORDER),
                    )
                })
                .child(match brand {
                    Some(source) => brand_mono(source, size, color),
                    None => icons::icon(icon, size, color).into_any_element(),
                })
        },
        on_click,
    )
    .role(gpui::Role::Button)
    .aria_label(label)
    .tooltip(tip(label))
}
