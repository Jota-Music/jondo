use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, Entity, Focusable as _, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};

use gpui_kit::component::input::InputState;

use crate::music::rooms;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{button, field, scroll, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::app::{Jondo, Route};

use super::controls::{action, pair};

pub(super) fn join_panel(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> Div {
    sync(app, window, cx);
    let body_scroll = app.pane("rooms-join");

    let code = app.rooms.read(cx).draft_code.clone();
    let password = app.rooms.read(cx).draft_password.clone();
    let relay = app.rooms.read(cx).relay.trim().to_owned();
    let current = app.rooms.read(cx).code.clone();
    let active = app.rooms.read(cx).active();
    let live = app.rooms.read(cx).live();
    let connecting = app.rooms.read(cx).connecting();
    let joined = app.rooms.read(cx).joined;
    let peers = app.rooms.read(cx).peers;
    let error = app.rooms.read(cx).error.clone();
    let ready = !relay.is_empty() && !code.trim().is_empty();

    let code_field = app.field("room-code", &code, "party-42", window, cx);
    let password_field = app.secret("room-password", &password, t("Room password"), window, cx);

    // The panel opens ready to type: the code is the reason it is here, and a
    // focused, selected field lets the reader rewrite it or press Enter without
    // a second tap.
    if app.rooms_ui.focus {
        app.rooms_ui.focus = false;
        code_field.update(cx, |state, cx| {
            state.focus_handle(cx).focus(window, cx);
            state.select_all(window, cx);
        });
    }

    let generate = cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
        let value = rooms::code();
        let password = app.saved_password(&value, cx);
        app.rooms.update(cx, |rooms, _| {
            rooms.draft_code = value.clone();
            rooms.draft_password = password;
        });
        app.set_field("room-code", &value, window, cx);
        let password = app.rooms.read(cx).draft_password.clone();
        app.set_field("room-password", &password, window, cx);
        cx.notify();
    });

    let status = if active {
        if live && joined {
            t("{} connected").replace("{}", &peers.to_string())
        } else if live {
            t("Joining...").to_owned()
        } else {
            t("Connecting...").to_owned()
        }
    } else if connecting {
        t("Connecting...").to_owned()
    } else {
        t("Offline").to_owned()
    };

    let tint = if active {
        if live { theme::GREEN } else { theme::AMBER }
    } else {
        theme::MUTED
    };

    let hint = active.then(|| t("You are in room {}.").replace("{}", &current));

    let mut content = div()
        .id("rooms-join-body")
        .flex()
        .flex_col()
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&body_scroll)
        .gap(theme::unit(8.0))
        .p(theme::unit(16.0))
        .child(boxed(
            t("Room code"),
            &code_field,
            false,
            true,
            Some(
                button::icon_named(
                    "rooms-generate",
                    icons::REFRESH_CW,
                    16.0,
                    theme::FAINT,
                    28.0,
                    true,
                    t("Generate"),
                    generate,
                )
                .into_any_element(),
            ),
            cx,
        ))
        .child(boxed(
            t("Room password"),
            &password_field,
            true,
            false,
            None,
            cx,
        ));

    if let Some(hint) = hint {
        content = content.child(text::text(hint, 12.0, theme::FAINT));
    }

    content = content.child(pair([
        action(
            "rooms-enter",
            t("Join"),
            icons::LOG_IN,
            !ready,
            cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                app.enter_room(cx);
                cx.notify();
            }),
        ),
        action(
            "rooms-save",
            t("Save"),
            icons::BOOKMARK_PLUS,
            !ready,
            cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                app.submit_room(cx);
                cx.notify();
            }),
        ),
    ]));

    if active && !joined {
        content = content.child(text::text(
            t("Waiting for the room to load..."),
            12.0,
            theme::FAINT,
        ));
    }

    if let Some(error) = error {
        content = content.child(text::text(error, 12.0, theme::DANGER));
    }

    content = content.child(footer(&relay, cx));

    let body = div()
        .relative()
        .flex_1()
        .min_h(theme::unit(0.0))
        .child(content)
        .child(scroll::bar("rooms-join", &body_scroll));

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(theme::unit(0.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::unit(8.0))
                .pl(theme::unit(22.0))
                .pr(theme::unit(56.0))
                .py(theme::unit(12.0))
                .child(icons::icon(icons::TURNTABLE, 22.0, tint))
                .child(text::weighted(
                    t("Rooms"),
                    14.0,
                    theme::TEXT,
                    theme::Weight::Medium,
                ))
                .child(
                    text::truncated(status, 12.0, theme::FAINT, theme::Weight::Regular)
                        .flex_1()
                        .min_w(theme::unit(0.0)),
                ),
        )
        .child(div().w_full().h(theme::unit(1.0)).bg(theme::BORDER))
        .child(body)
}

fn boxed(
    label: &'static str,
    state: &Entity<InputState>,
    masked: bool,
    mono: bool,
    trailing: Option<AnyElement>,
    cx: &gpui::App,
) -> Div {
    let input = field::input(state).aria_label(t(label));
    let input = if mono {
        input.font_family(theme::MONO)
    } else {
        input
    };
    let roomy = masked || trailing.is_some();
    let input = if roomy {
        input.flex_1().min_w(theme::unit(0.0))
    } else {
        input
    };

    div()
        .h(theme::unit(40.0))
        .w_full()
        .rounded(theme::unit(8.0))
        .border_1()
        .border_color(theme::BORDER)
        .bg(theme::ZINC_900)
        .px(theme::unit(12.0))
        .when(roomy, |this| this.pr(theme::unit(6.0)))
        .flex()
        .items_center()
        .block_mouse_except_scroll()
        .child(input)
        .children(trailing)
        .children(masked.then(|| field::reveal(state, cx)))
}

/// The form is the source of truth, so opening the sheet from a saved room (or
/// after generating a code) moves the inputs instead of leaving the last typed
/// value in place.
fn sync(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) {
    let code = app.rooms.read(cx).draft_code.clone();
    if app.value("room-code", cx) != code {
        app.set_field("room-code", &code, window, cx);
    }

    let password = app.rooms.read(cx).draft_password.clone();
    if app.value("room-password", cx) != password {
        app.set_field("room-password", &password, window, cx);
    }
}

fn footer(relay: &str, cx: &mut Context<Jondo>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme::unit(4.0))
        .pt(theme::unit(4.0))
        .child(
            text::truncated(
                t("Relay: {url}").replace("{url}", relay),
                12.0,
                theme::ZINC_600,
                theme::Weight::Regular,
            )
            .flex_1(),
        )
        .child(
            div()
                .id("rooms-settings")
                .flex_none()
                .cursor_pointer()
                .underline()
                .on_click(cx.listener(|app, _: &gpui::ClickEvent, _, cx| {
                    app.ui.closing = Some(std::time::Instant::now());
                    app.open(Route::Settings, cx);
                    cx.notify();
                }))
                .child(text::text(t("Settings"), 12.0, theme::ZINC_600)),
        )
}
