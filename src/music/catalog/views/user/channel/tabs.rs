use gpui::{Context, IntoElement};

use crate::shared::ui::views::components::narrow;
use crate::shared::ui::views::components::tab::{self, Tab};
use crate::shared::ui::views::design::icons;
use crate::shell::app::Jondo;

pub(super) fn tab_button(
    cx: &mut Context<Jondo>,
    id: &'static str,
    icon: icons::Icon,
    active: bool,
    target: &'static str,
) -> impl IntoElement {
    // A finger needs the larger target the phone gives every toolbar button.
    let side = if narrow() { 40.0 } else { 32.0 };
    tab::icon(
        Tab {
            id: id.into(),
            icon,
            size: side / 2.0,
            active,
            height: side,
            radius: 6.0,
            divider: false,
            label: None,
        },
        cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
            app.ui.channel_tab = target.to_owned();
            cx.notify();
        }),
    )
}
