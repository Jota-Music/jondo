use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Context, Focusable as _, IntoElement, ParentElement, Styled, Window, div, px,
};

use crate::app::views::App;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::field;

use super::sheet::{accent_button, sheet};

pub(crate) fn rename(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let Some((id, name)) = app.ui.rename.clone() else {
        return div().into_any_element();
    };

    let field = app.field("rename", &name, t("Playlist name"), window, cx);
    if app
        .ui
        .dialog_at
        .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
    {
        field.update(cx, |state, cx| state.focus_handle(cx).focus(window, cx));
    }

    let submit = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
        let value = this.value("rename", cx);
        if !value.trim().is_empty() {
            this.rename_playlist(&id, &value, cx);
            this.ui.closing = Some(Instant::now());
        }

        cx.notify();
    });

    sheet(
        app,
        "rename-playlist",
        t("Rename playlist"),
        18.0,
        app.ui.closing,
        app.player.read(cx).current().is_some(),
        window,
        cx,
        div()
            .p(px(24.0))
            .flex()
            .gap(px(8.0))
            .child(field::text(&field).flex_1())
            .child(accent_button("rename-submit", t("Save"), app, submit)),
    )
}
