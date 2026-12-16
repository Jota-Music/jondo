use crate::shared::ui::views::components::{button, surface, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};

pub(crate) fn section(
    icon: Icon,
    title: &str,
    action: Option<AnyElement>,
    body: impl IntoElement,
) -> AnyElement {
    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icons::icon(icon, 18.0, theme::MUTED))
                .child(text::weighted(
                    title.to_owned(),
                    14.0,
                    theme::ZINC_200,
                    theme::Weight::SemiBold,
                )),
        );
    if let Some(action) = action {
        header = header.child(action);
    }

    // Translucent, so the ambient glow shows through the card the way it does
    // on the web build.
    surface(16.0, theme::alpha(theme::ZINC_900, 0.4), theme::ZINC_800)
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(body)
        .into_any_element()
}

/// A box inside a section: a ring with no fill, so the ambient glow reaches the
/// settings the way it reaches everything else behind them.
pub(crate) fn card(inner: impl IntoElement) -> Div {
    surface(12.0, gpui::transparent_black().into(), theme::ZINC_800)
        .p(px(12.0))
        .child(inner)
}

pub(crate) fn accent_button(
    id: &'static str,
    label: &'static str,
    full: bool,
    app: &App,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let fill = app.accent;
    let color = app.binary;
    div()
        .id(id)
        .when(full, |this| this.w_full())
        .h(px(32.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(px(8.0))
        .bg(fill)
        .cursor_pointer()
        .on_click(on_click)
        .child(text::weighted(label, 12.0, color, theme::Weight::SemiBold))
}

pub(crate) fn danger_button(
    id: &'static str,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(32.0))
        .px(px(12.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(theme::alpha(theme::rgb(0x7f1d1d), 0.5))
        .cursor_pointer()
        .on_click(on_click)
        .child(text::weighted(
            label,
            12.0,
            theme::rgb(0xfecaca),
            theme::Weight::SemiBold,
        ))
}

pub(crate) fn filled_button(
    id: &'static str,
    label: impl Into<SharedString>,
    loading: bool,
    enabled: bool,
    full: bool,
    large: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let height = if large { 40.0 } else { 32.0 };
    let padding = if large { 16.0 } else { 12.0 };
    let gap = if large { 8.0 } else { 6.0 };
    let size = if large { 14.0 } else { 12.0 };
    div()
        .id(id)
        .when(full, |this| this.w_full())
        .h(px(height))
        .px(px(padding))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(gap))
        .rounded(px(8.0))
        .bg(theme::ZINC_800)
        .on_click(on_click)
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(|style| style.bg(theme::ZINC_700))
        })
        .when(!enabled, |this| this.opacity(0.5).cursor_default())
        .when(loading, |this| {
            this.child(button::spinner(14.0, theme::ZINC_100))
        })
        .child(text::weighted(
            label,
            size,
            theme::ZINC_100,
            theme::Weight::SemiBold,
        ))
}

/// A settings button that can be a primary action (accent) or a quiet one
/// (surface with a ring), with the icon and the enabled state in front so a
/// backup can say which one it offers and when it can be taken.
#[allow(clippy::too_many_arguments)]
pub(crate) fn action(
    id: &'static str,
    label: &'static str,
    icon: Icon,
    accent: bool,
    full: bool,
    enabled: bool,
    app: &App,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let fill = if accent { app.accent } else { theme::SURFACE };
    let color = if accent { app.binary } else { theme::ZINC_100 };
    let border = if accent { app.accent } else { theme::ZINC_700 };
    div()
        .id(id)
        .when(full, |this| this.w_full())
        .h(px(32.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(border)
        .bg(fill)
        .role(gpui::Role::Button)
        .aria_label(label)
        .when(enabled, |this| {
            this.cursor_pointer().hover(move |style| {
                if accent {
                    style.opacity(0.85)
                } else {
                    style.border_color(theme::FAINT)
                }
            })
        })
        .when(!enabled, |this| this.opacity(0.5).cursor_default())
        .when(enabled, |this| this.on_click(on_click))
        .child(icons::icon(icon, 12.0, color))
        .child(text::weighted(label, 12.0, color, theme::Weight::SemiBold))
}
