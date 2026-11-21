use std::time::Instant;

use gpui::{AnyElement, Context, ParentElement, Styled, Window, div, px};

use crate::app::views::App;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::text;
use crate::shared::ui::views::design::theme;

use super::sheet::{danger_button, outline_button, sheet};

pub(crate) fn confirm(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    id: &str,
) -> AnyElement {
    let name = app
        .store
        .playlist(id)
        .map(|playlist| playlist.name.clone())
        .unwrap_or_else(|| t("this playlist").to_owned());
    let id = id.to_owned();
    let remove = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
        this.delete_playlist(&id, cx);
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });
    let cancel = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });

    sheet(
        app,
        "confirm-delete",
        t("Delete playlist"),
        16.0,
        app.ui.closing,
        app.player.read(cx).current().is_some(),
        window,
        cx,
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(text::text(
                t("Delete “{name}”? This cannot be undone.").replace("{name}", &name),
                14.0,
                theme::MUTED,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(outline_button("confirm-cancel", t("Cancel"), app, cancel))
                    .child(danger_button("confirm-delete", t("Delete"), app, remove)),
            ),
    )
}

pub(crate) fn confirm_remove(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    playlist: &str,
    ids: Vec<String>,
) -> AnyElement {
    let cancel = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });
    let playlist = playlist.to_owned();
    let remove = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
        for id in &ids {
            this.remove_song(&playlist, id, cx);
        }

        this.clear_selection();
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });
    sheet(
        app,
        "confirm-remove",
        t("Remove from playlist"),
        16.0,
        app.ui.closing,
        app.player.read(cx).current().is_some(),
        window,
        cx,
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(text::text(t("Are you sure?"), 14.0, theme::MUTED))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(outline_button("remove-cancel", t("Cancel"), app, cancel))
                    .child(danger_button("remove-confirm", t("Remove"), app, remove)),
            ),
    )
}
