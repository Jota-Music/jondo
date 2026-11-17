use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};

use crate::music::rooms;
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::components::select::{self, Select};
use crate::shared::ui::views::components::{switch, text};
use crate::shared::ui::views::design::icons::Icon;
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;
use crate::shell::views::menu::{self, Menu};

use super::chrome::section;

mod about;
mod relay;
mod visuals;

pub(super) use about::show as about;
pub(super) use relay::show as relay;
pub(super) use visuals::show as visuals;

pub(super) fn language(app: &mut Jondo, cx: &mut Context<Jondo>) -> AnyElement {
    let current = match i18n::locale() {
        i18n::Locale::En => "English",
        i18n::Locale::Es => "Español",
    };

    let open = app
        .menu
        .as_ref()
        .is_some_and(|menu| menu.from(&"settings-language".into()));
    section(
        Icon::Languages,
        t("Language"),
        None,
        div()
            .flex()
            .flex_col()
            .gap(theme::unit(12.0))
            .child(text::text(
                t("Choose the language of the interface."),
                12.0,
                theme::FAINT,
            ))
            .child(select::show(
                Select {
                    id: "settings-language",
                    title: t("Language"),
                    label: current.to_owned(),
                    open,
                    icon: None,
                    chevron: true,
                    full: true,
                    radius: 8.0,
                    border: theme::ZINC_800,
                },
                cx.listener(|app, event: &gpui::ClickEvent, _, cx| {
                    menu::toggle(
                        app,
                        "settings-language",
                        Menu::choice(
                            event.position(),
                            t("Language"),
                            menu::languages(i18n::locale()),
                        ),
                    );
                    app.notify_shell(cx);
                }),
            )),
    )
}

#[cfg(not(target_os = "android"))]
pub(super) fn discord(app: &mut Jondo, cx: &mut Context<Jondo>) -> AnyElement {
    let enabled = app.store.discord;
    section(
        Icon::Headphones,
        t("Discord"),
        Some(
            switch(
                "discord-switch",
                enabled,
                app.accent,
                cx.listener(|app, value: &bool, _, cx| {
                    app.set_discord(*value, cx);
                    cx.notify();
                }),
            )
            .into_any_element(),
        ),
        text::text(
            t("Show what you are listening to in your Discord profile."),
            12.0,
            theme::FAINT,
        ),
    )
}

#[cfg(target_os = "android")]
pub(super) fn playback(app: &mut Jondo, cx: &mut Context<Jondo>) -> AnyElement {
    section(
        Icon::Headphones,
        t("Playback"),
        None,
        div()
            .flex()
            .flex_col()
            .gap(theme::unit(16.0))
            .child(toggle(
                "pause-disconnect",
                "Pause when headphones disconnect",
                "Stop when audio falls back to the phone speaker, like a Bluetooth or wired disconnect.",
                app.store.pause_on_disconnect,
                app.accent,
                cx.listener(|app, value: &bool, _, cx| {
                    app.set_pause_on_disconnect(*value, cx);
                    cx.notify();
                }),
            ))
            .child(toggle(
                "pause-focus",
                "Pause when other apps take audio",
                "Stop for calls and other apps that start playing audio.",
                app.store.pause_on_focus,
                app.accent,
                cx.listener(|app, value: &bool, _, cx| {
                    app.set_pause_on_focus(*value, cx);
                    cx.notify();
                }),
            )),
    )
}

#[cfg(target_os = "android")]
fn toggle(
    id: &'static str,
    title: &'static str,
    body: &'static str,
    checked: bool,
    accent: gpui::Rgba,
    change: impl Fn(&bool, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(theme::unit(12.0))
        .child(
            div()
                .flex_1()
                .min_w(theme::unit(0.0))
                .flex()
                .flex_col()
                .gap(theme::unit(4.0))
                .child(text::text(t(title), 13.0, theme::ZINC_100))
                .child(text::text(t(body), 12.0, theme::FAINT)),
        )
        .child(switch(id, checked, accent, change))
        .into_any_element()
}

/// The native counterpart of Jota's idle reload: there is no WebView to reload,
/// so the decoded covers are dropped and the freed pages go back to the kernel.
#[cfg(not(target_os = "android"))]
pub(super) fn memory(app: &mut Jondo, cx: &mut Context<Jondo>) -> AnyElement {
    let enabled = app.store.trim_memory;
    section(
        Icon::Moon,
        t("Background memory"),
        Some(
            switch(
                "memory-switch",
                enabled,
                app.accent,
                cx.listener(|app, value: &bool, _, cx| {
                    app.set_trim_memory(*value, cx);
                    cx.notify();
                }),
            )
            .into_any_element(),
        ),
        text::text(
            t(
                "Free cached covers after the app has been idle for a while to reclaim memory. Playback is not affected.",
            ),
            12.0,
            theme::FAINT,
        ),
    )
}

/// The relay fields save themselves: typing writes the value to the store and
/// queues a check, so a token does not need the field to lose focus.
pub(super) fn wire(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) {
    use gpui_kit::component::input::InputEvent;

    let url = app.rooms.read(cx).relay.clone();
    let token = app.rooms.read(cx).token.clone();
    let url_field = app.field("relay-url", &url, "relay.example.com", window, cx);
    let token_field = app.secret("relay-token", &token, "", window, cx);

    app.subscriptions.push(cx.subscribe_in(
        &url_field,
        window,
        |app, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let value = app.value("relay-url", cx);
                app.rooms.update(cx, |rooms, _| rooms.relay = value);
                app.persist(cx);
                if app.rooms.read(cx).relay.trim().is_empty() {
                    app.rooms.update(cx, |rooms, _| rooms.check_due = None);
                    app.rooms
                        .update(cx, |rooms, _| rooms.verdict = rooms::RelayCheck::default());
                    app.rooms
                        .update(cx, |rooms, _| rooms.token_required = false);
                } else {
                    app.rooms.update(cx, |rooms, _| rooms.schedule_check());
                }

                cx.notify();
            }
            InputEvent::Blur | InputEvent::PressEnter { .. } => {
                if app.rooms.read(cx).relay_locked {
                    return;
                }

                let value = app.value("relay-url", cx).trim().to_owned();
                app.rooms.update(cx, |rooms, _| rooms.relay = value.clone());
                app.set_field("relay-url", &value, window, cx);
                app.persist(cx);
                app.check_relay(cx);
                // Enter commits the address and hands the field back, the way
                // blurring it does.
                if matches!(event, InputEvent::PressEnter { .. }) {
                    window.blur(cx);
                }
                cx.notify();
            }
            _ => {}
        },
    ));

    app.subscriptions.push(cx.subscribe_in(
        &token_field,
        window,
        |app, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                let value = app.value("relay-token", cx);
                app.rooms.update(cx, |rooms, _| rooms.token = value);
                app.persist(cx);
                if !app.rooms.read(cx).relay.trim().is_empty() {
                    app.rooms.update(cx, |rooms, _| rooms.schedule_check());
                }

                cx.notify();
            }
            InputEvent::Blur | InputEvent::PressEnter { .. } => {
                if app.rooms.read(cx).relay_locked {
                    return;
                }

                let value = app.value("relay-token", cx).trim().to_owned();
                app.rooms.update(cx, |rooms, _| rooms.token = value.clone());
                app.set_field("relay-token", &value, window, cx);
                app.persist(cx);
                app.check_relay(cx);
                cx.notify();
            }
            _ => {}
        },
    ));

    // The glow's knobs commit once the field is done, so the intermediate
    // states of typing never reach the store and the panel cannot fight the
    // keyboard. The setter clamps, and the field is handed back its own value.
    knob(
        app,
        window,
        cx,
        "visuals-glow",
        |app| app.store.glow,
        Jondo::set_glow,
    );
    knob(
        app,
        window,
        cx,
        "visuals-mote",
        |app| app.store.mote,
        Jondo::set_mote,
    );
}

/// Moves a knob one step from what its field shows, so a half-typed value
/// steps from the number on screen and not from the last committed one. The
/// setter clamps, and the field takes the clamped number back.
#[allow(clippy::too_many_arguments)]
pub(super) fn nudge(
    app: &mut Jondo,
    window: &mut Window,
    cx: &mut Context<Jondo>,
    key: &'static str,
    delta: i16,
    range: (u8, u8),
    read: fn(&Jondo) -> u8,
    change: fn(&mut Jondo, u8, &gpui::App),
) {
    let current = app
        .value(key, cx)
        .trim()
        .parse::<u8>()
        .unwrap_or_else(|_| read(app));
    let next = (i16::from(current) + delta).clamp(i16::from(range.0), i16::from(range.1)) as u8;
    change(app, next, cx);
    app.set_field(key, &next.to_string(), window, cx);
}

fn knob(
    app: &mut Jondo,
    window: &mut Window,
    cx: &mut Context<Jondo>,
    key: &'static str,
    read: fn(&Jondo) -> u8,
    change: fn(&mut Jondo, u8, &gpui::App),
) {
    use gpui_kit::component::input::InputEvent;

    let field = app.field(key, &read(app).to_string(), "", window, cx);
    // The field takes digits and nothing else, up to the three a percentage
    // needs: a letter or a fourth digit never reaches the store. A number past
    // the range is still allowed while typing and clamped when the field is
    // done, so the caret never fights the clamp in the middle of an edit.
    field.update(cx, |state, cx| {
        state.set_validator(
            |text, _| text.len() <= 3 && text.bytes().all(|byte| byte.is_ascii_digit()),
            cx,
        );
    });
    app.subscriptions.push(cx.subscribe_in(
        &field,
        window,
        move |app, _, event: &InputEvent, window, cx| {
            // A keystroke repaints so an out-of-range number can turn the range
            // amber while it is still being typed; only a finished edit commits.
            if matches!(event, InputEvent::Change) {
                cx.notify();
                return;
            }

            if !matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                return;
            }

            let percent = app.value(key, cx).trim().parse::<u8>().unwrap_or(read(app));
            change(app, percent, cx);
            app.set_field(key, &read(app).to_string(), window, cx);
            cx.notify();
        },
    ));
}
