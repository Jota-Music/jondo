use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, Focusable as _, InteractiveElement, IntoElement, ParentElement,
    Styled, Window, div,
};

use crate::shared::i18n::t;
use crate::shared::storage::domain::{GLOW, GLOW_RANGE, MOTE, MOTE_RANGE};
use crate::shared::ui::views::components::{button, field, switch, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::app::Jondo;

use super::super::chrome::section;
use super::nudge;

pub(crate) fn show(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> AnyElement {
    let enabled = app.store.backdrop;
    let (glow, mote) = (app.store.glow, app.store.mote);
    let glow_field = app.field("visuals-glow", &glow.to_string(), "", window, cx);
    let mote_field = app.field("visuals-mote", &mote.to_string(), "", window, cx);
    let glow_focused = glow_field.read(cx).focus_handle(cx).is_focused(window);
    let mote_focused = mote_field.read(cx).focus_handle(cx).is_focused(window);
    let glow_warn = out_of_range(&app.value("visuals-glow", cx), GLOW_RANGE);
    let mote_warn = out_of_range(&app.value("visuals-mote", cx), MOTE_RANGE);
    // The arrow only acts, and only reads as live, while there is something to
    // undo: the glow is on and the number is off the one the app ships with.
    let reset_glow = enabled && glow != GLOW;
    let reset_mote = enabled && mote != MOTE;

    section(
        Icon::Palette,
        t("Visuals"),
        None,
        div()
            .debug_selector(|| "settings-visuals".to_owned())
            .flex()
            .flex_col()
            .gap(theme::unit(16.0))
            .child(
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
                            .child(text::text(
                                t("Ambient background"),
                                14.0,
                                theme::ZINC_200,
                            ))
                            .child(text::text(
                                t(
                                    "A soft glow in the colour of the playing cover, behind the content.",
                                ),
                                12.0,
                                theme::FAINT,
                            )),
                    )
                    .child(
                        switch(
                            "visuals-backdrop",
                            enabled,
                            app.accent,
                            cx.listener(|app, value: &bool, _, cx| {
                                app.set_backdrop(*value, cx);
                                cx.notify();
                            }),
                        )
                        .into_any_element(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::unit(16.0))
                    .child(percent(
                        t("Glow intensity"),
                        GLOW_RANGE,
                        glow_warn,
                        field::number(
                            "visuals-glow",
                            &glow_field,
                            field::NumberState {
                                disabled: !enabled,
                                focused: glow_focused,
                                warn: glow_warn,
                                can_decrease: enabled && glow > GLOW_RANGE.0,
                                can_increase: enabled && glow < GLOW_RANGE.1,
                            },
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                step_glow(app, -1, window, cx)
                            }),
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                step_glow(app, 1, window, cx)
                            }),
                        ),
                        reset_glow,
                        button::icon_named(
                            "visuals-glow-reset",
                            icons::ROTATE_CCW,
                            13.0,
                            theme::FAINT,
                            32.0,
                            reset_glow,
                            t("Reset"),
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                app.set_glow(GLOW, cx);
                                app.set_field("visuals-glow", &GLOW.to_string(), window, cx);
                                cx.notify();
                            }),
                        ),
                    ))
                    .child(percent(
                        t("Particle size"),
                        MOTE_RANGE,
                        mote_warn,
                        field::number(
                            "visuals-mote",
                            &mote_field,
                            field::NumberState {
                                disabled: !enabled,
                                focused: mote_focused,
                                warn: mote_warn,
                                can_decrease: enabled && mote > MOTE_RANGE.0,
                                can_increase: enabled && mote < MOTE_RANGE.1,
                            },
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                step_mote(app, -1, window, cx)
                            }),
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                step_mote(app, 1, window, cx)
                            }),
                        ),
                        reset_mote,
                        button::icon_named(
                            "visuals-mote-reset",
                            icons::ROTATE_CCW,
                            13.0,
                            theme::FAINT,
                            32.0,
                            reset_mote,
                            t("Reset"),
                            cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                                app.set_mote(MOTE, cx);
                                app.set_field("visuals-mote", &MOTE.to_string(), window, cx);
                                cx.notify();
                            }),
                        ),
                    )),
            ),
    )
}

/// A percentage the user sets once and reads back: its label, the field with
/// its steppers, the arrow that returns it to the value the app ships with and,
/// under the field, the range it accepts. A reset with nothing to undo sits
/// dimmed, so the row says which knob is off its default; a number typed past
/// the range turns the range amber, so the clamp on blur never surprises.
fn percent(
    label: &str,
    range: (u8, u8),
    warn: bool,
    field: Div,
    reset: bool,
    arrow: impl IntoElement,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(theme::unit(6.0))
        .child(text::text(label, 14.0, theme::ZINC_200))
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::unit(8.0))
                .child(field)
                .child(
                    div()
                        .flex()
                        .when(!reset, |this| this.opacity(0.35))
                        .child(arrow),
                ),
        )
        .child(text::text(
            format!("{}–{}%", range.0, range.1),
            12.0,
            if warn { theme::AMBER } else { theme::FAINT },
        ))
}

/// A number outside the range its setter clamps to. Empty and half-typed
/// values are not warnings: the field is allowed to pass through them.
fn out_of_range(value: &str, range: (u8, u8)) -> bool {
    value
        .trim()
        .parse::<u8>()
        .is_ok_and(|value| !(range.0..=range.1).contains(&value))
}

fn step_glow(app: &mut Jondo, delta: i16, window: &mut Window, cx: &mut Context<Jondo>) {
    nudge(
        app,
        window,
        cx,
        "visuals-glow",
        delta,
        GLOW_RANGE,
        |app| app.store.glow,
        Jondo::set_glow,
    );
    cx.notify();
}

fn step_mote(app: &mut Jondo, delta: i16, window: &mut Window, cx: &mut Context<Jondo>) {
    nudge(
        app,
        window,
        cx,
        "visuals-mote",
        delta,
        MOTE_RANGE,
        |app| app.store.mote,
        Jondo::set_mote,
    );
    cx.notify();
}
