use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px,
};

use crate::library::views::track::actions;
use crate::shared::ui::views::components::hold;
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use crate::shell::views::menu::Menu;

use super::{disc, info};

pub fn panel(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let narrow = window.viewport_size().width < px(768.0);
    if narrow || app.compact || app.player.read(cx).current().is_none() {
        return div().into_any_element();
    }

    let has_song = app.player.read(cx).current().is_some();
    let entity = cx.entity();
    div()
        .debug_selector(|| "player-panel".to_owned())
        .w_full()
        .flex_none()
        .pt(px(24.0))
        .pb(px(24.0))
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                let items = actions::current(this, cx, Vec::new());
                if items.is_empty() {
                    return;
                }

                this.menu = Some(Menu::context(event.position, None, items, 0.0));
                this.notify_shell(cx);
            }),
        )
        .child(hold::hold(move |position, _, cx| {
            entity.update(cx, |this, cx| {
                let items = actions::current(this, cx, Vec::new());
                if items.is_empty() {
                    return;
                }

                this.menu = Some(Menu::context(position, None, items, 0.0));
                this.notify_shell(cx);
            });
        }))
        .child(crate::shared::ui::views::components::column(
            div()
                .flex()
                .gap(px(24.0))
                .child(disc::disc(app, cx, theme::PLAYER_DISC, has_song))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .child(info::info(
                            app,
                            cx,
                            has_song,
                            window.viewport_size().width.as_f32(),
                        )),
                ),
        ))
        .into_any_element()
}
