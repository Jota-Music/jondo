use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::ui::views::components::scroll;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use crate::shell::views::sheet;

use super::disc::disc;
use super::info::info;

pub fn overlay(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if window.viewport_size().width >= px(768.0) {
        return div().into_any_element();
    }

    if let Some(at) = app.ui.player_closing
        && at.elapsed() >= sheet::DURATION
    {
        app.ui.player_closing = None;
        cx.notify();
    }

    if !app.ui.player_open && app.ui.player_closing.is_none() {
        return div().into_any_element();
    }

    let closing = app.ui.player_closing;
    let has_song = app.player.read(cx).current().is_some();
    let viewport = window.viewport_size();
    let scroll = app.pane("player");
    let top = scroll.clone();
    let content = div().flex().flex_col().flex_1().min_h(px(0.0)).child(
        div()
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .child(
                div()
                    .id("player-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .px(px(24.0))
                            .pt(px(16.0))
                            .pb(px(16.0))
                            .child(div().flex().justify_center().child(disc(
                                app,
                                cx,
                                theme::PLAYER_DISC,
                                has_song,
                            )))
                            .child(div().pt(px(16.0)).child(info(
                                app,
                                cx,
                                has_song,
                                viewport.width.as_f32(),
                            ))),
                    ),
            )
            .child(scroll::bar("player", &scroll)),
    );

    sheet::Sheet::new(
        "player",
        closing,
        |this, _, cx| {
            this.close_player();
            cx.notify();
        },
        content,
    )
    .mobile(true)
    .bar(true)
    .at_top(move || top.offset().y >= gpui::px(0.0))
    .show(window, cx)
}
