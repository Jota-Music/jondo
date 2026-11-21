use gpui::prelude::FluentBuilder as _;
use gpui::{IntoElement, ParentElement, Styled, Window, div, px};

use crate::shared::ui::views::components::{button, hover, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

#[allow(clippy::too_many_arguments)]
pub(crate) fn tab_button(
    key: &str,
    label: &str,
    active: bool,
    loading: bool,
    icon: icons::Icon,
    count: Option<usize>,
    width: f32,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let key = key.to_owned();
    let label = label.to_owned();
    let disabled = loading || count == Some(0);
    hover::hover(
        format!("artist-tab-{key}"),
        !disabled,
        move |fade| {
            let foreground = if active {
                theme::TEXT
            } else {
                theme::mix(theme::MUTED, theme::rgb(0xffffff), fade)
            };

            div()
                .w(px(width))
                .h(px(36.0))
                .flex_none()
                .px(px(12.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(if active {
                    theme::ZINC_600
                } else {
                    theme::ZINC_800
                })
                .bg(if active {
                    theme::ZINC_900
                } else {
                    theme::SURFACE
                })
                .when(disabled, |this| this.opacity(0.4))
                .child(icons::icon(icon, 14.0, foreground))
                .child(div().flex_1().min_w(px(0.0)).child(text::text(
                    label.clone(),
                    14.0,
                    foreground,
                )))
                .when(loading, |this| {
                    this.child(button::spinner(12.0, theme::FAINT))
                })
                .when_some(count, |this, count| {
                    this.child(text::text(
                        count.to_string(),
                        12.0,
                        if active {
                            theme::FAINT
                        } else {
                            theme::ZINC_600
                        },
                    ))
                })
        },
        on_click,
    )
}
