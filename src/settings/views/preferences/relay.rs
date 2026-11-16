use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div,
};

use crate::music::rooms::{Status, TokenState};
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{button, field, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;

use super::super::chrome::section;

pub(crate) fn show(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> AnyElement {
    let url = app.rooms.read(cx).relay.clone();
    if app.value("relay-url", cx) != url {
        app.set_field("relay-url", &url, window, cx);
    }

    let token = app.rooms.read(cx).token.clone();
    if app.value("relay-token", cx) != token {
        app.set_field("relay-token", &token, window, cx);
    }

    let locked = app.rooms.read(cx).relay_locked;
    let required = app.rooms.read(cx).token_required;
    let token_state = app.rooms.read(cx).verdict.token;
    let checking = app.rooms.read(cx).checking || app.rooms.read(cx).check_due.is_some();
    let checked = app.rooms.read(cx).checked_at.is_some();
    let error = app.rooms.read(cx).verdict.error.clone();

    let url_field = app.field("relay-url", &url, "relay.example.com", window, cx);
    let token_field = app.secret("relay-token", &token, "", window, cx);

    let mut body = div()
        .flex()
        .flex_col()
        .gap(theme::unit(12.0))
        .child(text::text(
            t("Relay server that syncs playback between devices. Rooms and their passwords are set from the Rooms panel."),
            12.0,
            theme::FAINT,
        ))
        .child(labelled(
            t("Relay server"),
            field::disabled(&url_field, locked),
        ));

    if locked {
        body = body.child(note(
            Icon::TriangleAlert,
            theme::FAINT,
            t("Pinned by RELAY_API_URL, so changes are not saved."),
        ));
    }

    if let Some(error) = &error {
        body = body.child(note(Icon::CircleAlert, theme::DANGER, error.clone()));
    }

    if required {
        let mut block = div()
            .flex()
            .flex_col()
            .gap(theme::unit(6.0))
            .child(labelled(
                t("Auth token"),
                field::secret_disabled(&token_field, locked, cx),
            ));
        if let Some(line) = token_status(token_state) {
            block = block.child(line);
        }

        body = body.child(block);
    }

    let room = app.rooms.read(cx).code.clone();
    if !room.is_empty() && app.rooms.read(cx).status != Status::Idle {
        let color = if app.rooms.read(cx).status == Status::Open {
            theme::GREEN
        } else {
            theme::AMBER
        };

        let peers = app.rooms.read(cx).peers.to_string();
        body = body.child(
            div()
                .id("relay-session")
                .w_full()
                .flex()
                .items_center()
                .gap(theme::unit(8.0))
                .px(theme::unit(12.0))
                .py(theme::unit(8.0))
                .rounded(theme::unit(8.0))
                .border_1()
                .border_color(theme::ZINC_800)
                .cursor_pointer()
                .hover(|style| style.border_color(theme::ZINC_700))
                .on_click(cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                    app.open_rooms(window, cx);
                    cx.notify();
                }))
                .child(icons::icon(Icon::Wifi, 14.0, color))
                .child(
                    text::truncated(
                        t("You are in room {}. Edit the code to switch rooms.")
                            .replace("{}", &room),
                        12.0,
                        color,
                        theme::Weight::Regular,
                    )
                    .flex_1(),
                )
                .child(text::numeric(
                    t("{} connected").replace("{}", &peers),
                    12.0,
                    color,
                )),
        );
    }

    section(
        Icon::Turntable,
        t("Rooms"),
        Some(relay_status(
            checking,
            checked,
            !url.trim().is_empty(),
            error.is_some(),
        )),
        body,
    )
}

fn relay_status(checking: bool, checked: bool, has_relay: bool, error: bool) -> AnyElement {
    if checking {
        return div()
            .flex()
            .items_center()
            .gap(theme::unit(6.0))
            .child(button::spinner(12.0, theme::MUTED))
            .child(text::text(t("Checking…"), 12.0, theme::MUTED))
            .into_any_element();
    }

    let (label, color, dot) = if error {
        ("Not connected", theme::DANGER, theme::DANGER)
    } else if checked && has_relay {
        ("Connected", theme::GREEN, theme::GREEN)
    } else {
        ("Not connected", theme::FAINT, theme::ZINC_700)
    };

    div()
        .flex()
        .items_center()
        .gap(theme::unit(6.0))
        .child(
            div()
                .w(theme::unit(6.0))
                .h(theme::unit(6.0))
                .rounded_full()
                .bg(dot),
        )
        .child(text::text(t(label), 12.0, color))
        .into_any_element()
}

fn token_status(token: TokenState) -> Option<AnyElement> {
    let (icon, color, text) = match token {
        TokenState::None => return None,
        TokenState::Required => (
            Icon::TriangleAlert,
            theme::AMBER,
            t("This relay requires an auth token."),
        ),
        TokenState::Accepted => (
            Icon::Check,
            theme::GREEN,
            t("The relay accepted this token."),
        ),
        TokenState::Rejected => (
            Icon::CircleAlert,
            theme::DANGER,
            t("The relay rejected this token."),
        ),
    };

    Some(note(icon, color, text).into_any_element())
}

fn labelled(label: &str, control: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(theme::unit(6.0))
        .child(text::weighted(
            label.to_owned(),
            12.0,
            theme::MUTED,
            theme::Weight::Medium,
        ))
        .child(control)
}

fn note(icon: Icon, color: gpui::Rgba, body: impl Into<gpui::SharedString>) -> gpui::Div {
    div()
        .flex()
        .items_start()
        .gap(theme::unit(6.0))
        .child(icons::icon(icon, 14.0, color))
        .child(
            text::text(body, 12.0, color)
                .flex_1()
                .min_w(theme::unit(0.0)),
        )
}
