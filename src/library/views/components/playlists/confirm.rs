use std::time::Instant;

use gpui::{AnyElement, Context, ParentElement, Styled, Window, div, px};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::text;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;

use super::sheet::{danger_button, outline_button, sheet};

/// The dialog both playlist confirmations paint: the question, a cancel and a
/// danger button, each closing the sheet after it acts.
#[allow(clippy::too_many_arguments)]
fn ask(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    id: &'static str,
    title: &'static str,
    question: String,
    cancel_id: &'static str,
    confirm_id: &'static str,
    label: &'static str,
    action: impl Fn(&mut App, &mut Context<App>) + 'static,
) -> AnyElement {
    let on_cancel = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });
    let on_confirm = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
        action(this, cx);
        this.ui.closing = Some(Instant::now());
        cx.notify();
    });

    sheet(
        app,
        id,
        title,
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
            .child(text::text(question, 14.0, theme::MUTED))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(outline_button(cancel_id, t("Cancel"), app, on_cancel))
                    .child(danger_button(confirm_id, label, app, on_confirm)),
            ),
    )
}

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

    ask(
        app,
        window,
        cx,
        "confirm-delete",
        t("Delete playlist"),
        t("Delete “{name}”? This cannot be undone.").replace("{name}", &name),
        "confirm-cancel",
        "confirm-delete",
        t("Delete"),
        move |this, cx| this.delete_playlist(&id, cx),
    )
}

pub(crate) fn confirm_remove(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    playlist: &str,
    ids: Vec<String>,
) -> AnyElement {
    let playlist = playlist.to_owned();

    ask(
        app,
        window,
        cx,
        "confirm-remove",
        t("Remove from playlist"),
        t("Are you sure?").to_owned(),
        "remove-cancel",
        "remove-confirm",
        t("Remove"),
        move |this, cx| {
            for id in &ids {
                this.remove_song(&playlist, id, cx);
            }

            this.clear_selection();
        },
    )
}
