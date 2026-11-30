//! The setup every component test repeats before it mounts a probe.

use gpui::TestAppContext;

use crate::shared::ui::views::design::theme;

/// The component kit and the theme, installed before a window exists.
pub(crate) fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });
}
