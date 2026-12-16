//! The headless window and the filesystem pin every integration test starts
//! from. Each file that mounts the shell calls these instead of repeating the
//! same setup.

#![allow(dead_code)]

use std::path::PathBuf;

use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

use jondo::settings::views::storage::{self, Store};
use jondo::shared::ui::views::design::theme;
use jondo::shell::views::App;

/// A home under the temporary folder, one per test binary.
pub fn home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jondo-{tag}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    storage::use_home(&dir);
    dir
}

/// The component kit and the theme, installed before a window exists.
pub fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });
}

/// A window on `store`, ready to paint.
pub fn boot(cx: &mut TestAppContext, store: Store) -> (Entity<App>, &mut VisualTestContext) {
    init(cx);
    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();
    (app, cx)
}

/// One painted frame, with the scheduled work it was waiting on.
pub fn frame(cx: &mut VisualTestContext) {
    draw(cx);
    cx.run_until_parked();
}

/// A frame that leaves the work it scheduled to the test.
pub fn draw(cx: &mut VisualTestContext) {
    // Dispatch animation callbacks before drawing, as the platform frame loop does.
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

/// Where the element a selector names was painted.
pub fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not painted"))
}

/// A left click on the element a selector names, then a frame.
pub fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let center = bounds(cx, selector).center();
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(center, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    frame(cx);
}
