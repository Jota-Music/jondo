use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::{button, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;

use super::super::chrome::{card, section};

pub(crate) fn show(app: &mut Jondo, cx: &mut Context<Jondo>) -> AnyElement {
    let version = env!("CARGO_PKG_VERSION");
    let update = app.settings.read(cx).update.clone();

    let mut card_body = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme::unit(12.0))
        .child(
            div()
                .min_w(theme::unit(0.0))
                .flex()
                .flex_col()
                .child(text::text(t("Version"), 12.0, theme::FAINT))
                .child(text::text(format!("v{version}"), 14.0, theme::ZINC_100)),
        );

    let mut actions = div().flex().items_center().gap(theme::unit(8.0));
    if let Some(info) = &update
        && info.available
    {
        let label = if app.ui.updating {
            t("Updating…").to_owned()
        } else if info.installable {
            format!("{} v{}", t("Update to"), info.latest)
        } else {
            format!("{} v{}", t("Download"), info.latest)
        };

        actions = actions.child(
            div()
                .id("about-download")
                .h(theme::unit(32.0))
                .px(theme::unit(12.0))
                .flex()
                .items_center()
                .gap(theme::unit(6.0))
                .rounded(theme::unit(8.0))
                .bg(app.accent)
                .when(app.ui.updating, |this| this.opacity(0.5).cursor_default())
                .when(!app.ui.updating, |this| this.cursor_pointer())
                .on_click(cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                    app.install_update(cx);
                    cx.notify();
                }))
                .child(if app.ui.updating {
                    button::spinner(12.0, app.binary).into_any_element()
                } else {
                    icons::icon(
                        if info.installable {
                            Icon::Download
                        } else {
                            Icon::ExternalLink
                        },
                        12.0,
                        app.binary,
                    )
                    .into_any_element()
                })
                .child(text::weighted(
                    label,
                    12.0,
                    app.binary,
                    theme::Weight::SemiBold,
                )),
        );
    }

    actions = actions.child(
        div()
            .id("about-github")
            .cursor_pointer()
            .on_click(|_, _, _| {
                crate::shared::platform::links::open("https://github.com/Jota-Music/jondo").ok();
            })
            .child(icons::icon(icons::Icon::Github, 18.0, theme::MUTED)),
    );
    card_body = card_body.child(actions);

    section(
        Icon::Info,
        t("About"),
        None,
        div()
            .flex()
            .flex_col()
            .gap(theme::unit(12.0))
            .child(card(card_body))
            .child(text::text(
                t("A minimal, native Jota. GPL-3.0."),
                12.0,
                theme::FAINT,
            )),
    )
}
