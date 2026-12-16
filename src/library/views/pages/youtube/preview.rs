use gpui::{
    Context, IntoElement, ParentElement, Rgba, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::ui::views::components::tip::tip;

use crate::shared::i18n::t;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::{button, hover, progress, text};
use crate::shared::ui::views::design::icons::{self, Icon};
use crate::shared::ui::views::design::theme;
use crate::shell::Drag;
use crate::shell::views::App;

pub(super) fn preview_bar(app: &mut App, cx: &mut Context<App>) -> impl IntoElement {
    let pending = app.preview.pending;
    let playing = app.preview.playing;
    let duration = app.preview.duration;
    let accent = app.accent;
    let fraction = if duration > 0.0 {
        (app.preview.progress / duration) as f32
    } else {
        0.0
    };

    let toggle = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        this.preview.toggle();
        cx.notify();
    });
    let entity = cx.entity();
    let seek = move |value: f32, commit: bool, _: &mut Window, cx: &mut gpui::App| {
        entity.update(cx, |this, cx| {
            this.ui.drag = if commit { None } else { Some(Drag::Preview) };
            this.preview.seek(value as f64 * duration);
            cx.notify();
        });
    };

    let stop = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
        this.stop_preview(cx);
        cx.notify();
    });
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.0))
        .border_b_1()
        .border_color(theme::BORDER)
        .px(px(12.0))
        .py(px(8.0))
        .child(
            div()
                .w(px(32.0))
                .h(px(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(if pending {
                    button::spinner(16.0, theme::ZINC_300).into_any_element()
                } else {
                    button::icon_flat_in(
                        Scope::App,
                        "youtube-preview",
                        if playing { icons::PAUSE } else { icons::PLAY },
                        16.0,
                        theme::ZINC_300,
                        32.0,
                        true,
                        toggle,
                    )
                    .into_any_element()
                }),
        )
        .child(text::numeric(
            crate::shared::kernel::app::format::time(app.preview.progress),
            12.0,
            theme::FAINT,
        ))
        .child(div().flex_1().min_w(px(0.0)).child(progress::Bar::new(
            fraction,
            None,
            progress::HEIGHT,
            accent,
            theme::ZINC_800,
            6.0,
            !pending && duration > 0.0,
            app.ui.drag == Some(Drag::Preview),
            seek,
        )))
        .child(text::numeric(
            crate::shared::kernel::app::format::time(duration),
            12.0,
            theme::FAINT,
        ))
        .child(crate::player::views::components::volume_control(
            app,
            cx,
            96.0,
            true,
            Drag::PreviewVolume,
        ))
        .child(soft_button(
            "youtube-preview-stop",
            icons::X,
            t("Stop preview"),
            theme::FAINT,
            stop,
        ))
}

fn soft_button(
    id: &'static str,
    icon: Icon,
    label: &'static str,
    color: Rgba,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    hover::hover_in(
        Scope::App,
        id,
        true,
        move |fade| {
            div()
                .w(px(32.0))
                .h(px(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .child(icons::icon(
                    icon,
                    16.0,
                    theme::mix(color, theme::TEXT, fade),
                ))
        },
        on_click,
    )
    .tooltip(tip(label))
}
