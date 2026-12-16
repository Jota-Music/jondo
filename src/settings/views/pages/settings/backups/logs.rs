use gpui::{AnyElement, Context, ParentElement, Styled, div, px};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::text;
use crate::shared::ui::views::design::icons::Icon;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;

use super::super::chrome::{accent_button, card, section};

pub(crate) fn logs(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    section(
        Icon::FileDown,
        t("Logs"),
        None,
        card(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(div().min_w(px(0.0)).child(text::text(
                    t("Save the application log to a file."),
                    12.0,
                    theme::FAINT,
                )))
                .child(accent_button(
                    "save-logs",
                    t("Download"),
                    false,
                    app,
                    cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                        this.save_logs();
                        cx.notify();
                    }),
                )),
        ),
    )
}
