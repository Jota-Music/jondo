use std::time::Instant;

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Rgba, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::text;
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;
use crate::shell::views::sheet;

/// Removing a room from the shelf is one tap away from the tile, so it asks
/// first: one round button cancels and the other confirms.
pub(super) fn show(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> AnyElement {
    let Some(id) = app.rooms_ui.confirm.clone() else {
        return div().into_any_element();
    };

    let cancel = cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
        app.ui.closing = Some(Instant::now());
        cx.notify();
    });
    let remove = cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
        app.forget_room(&id, cx);
        app.ui.closing = Some(Instant::now());
        cx.notify();
    });

    let body = div()
        .p(theme::unit(24.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(theme::unit(20.0))
        .child(text::text(t("Are you sure?"), 14.0, theme::ZINC_200).text_center())
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::unit(12.0))
                .child(round(
                    "rooms-confirm-cancel",
                    icons::X,
                    t("Cancel"),
                    theme::ZINC_900,
                    theme::ZINC_300,
                    cancel,
                ))
                .child(round(
                    "rooms-confirm-remove",
                    icons::CHECK,
                    t("Remove"),
                    theme::alpha(theme::rgb(0x7f1d1d), 0.5),
                    theme::rgb(0xfecaca),
                    remove,
                )),
        );

    sheet::Sheet::new(
        "rooms-confirm",
        app.ui.closing,
        |app, _, cx| {
            app.ui.closing = Some(Instant::now());
            cx.notify();
        },
        body,
    )
    .bar(app.player.read(cx).current().is_some())
    .show(window, cx)
}

fn round(
    id: &'static str,
    icon: Icon,
    label: &str,
    fill: Rgba,
    color: Rgba,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let label: SharedString = label.to_owned().into();
    let name = label.clone();
    div()
        .id(id)
        .w(theme::unit(44.0))
        .h(theme::unit(44.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(fill)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(label)
        .hover(move |style| style.bg(theme::mix(fill, theme::ZINC_700, 0.25)))
        .on_click(on_click)
        .tooltip(tip(name))
        .child(icons::icon(icon, 20.0, color))
}
