use gpui::{IntoElement, Window};

use crate::shared::ui::views::components::narrow;
use crate::shared::ui::views::components::tab::{self, Tab};
use crate::shared::ui::views::design::icons;

pub(crate) fn tab_button(
    id: &'static str,
    icon: icons::Icon,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    // A finger needs the larger target the phone gave every toolbar button.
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
        on_click,
    )
}
