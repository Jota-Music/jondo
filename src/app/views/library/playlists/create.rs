use std::time::{Duration, Instant};

use gpui::{AnyElement, Context, Focusable as _, ParentElement, Styled, Window, div, px};

use crate::app::views::App;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::field;

use super::sheet::{accent_button, sheet};

pub(crate) fn create(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let field = app.field("create", "", t("Playlist name"), window, cx);
    if app
        .ui
        .dialog_at
        .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
    {
        field.update(cx, |state, cx| state.focus_handle(cx).focus(window, cx));
    }

    let submit = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        let name = this.value("create", cx);
        if !name.trim().is_empty() {
            this.create_playlist(&name, cx);
            this.ui.closing = Some(Instant::now());
        }

        cx.notify();
    });

    sheet(
        app,
        "create-playlist",
        t("New playlist"),
        14.0,
        app.ui.closing,
        app.player.read(cx).current().is_some(),
        window,
        cx,
        div()
            .p(px(16.0))
            .flex()
            .gap(px(8.0))
            .child(field::text(&field).flex_1())
            .child(accent_button("create-submit", t("Create"), app, submit)),
    )
}
