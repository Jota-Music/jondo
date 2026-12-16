//! The headless window and the filesystem pin every view test starts from.
//!
//! The run gets a temporary home per test file, so a pass never reads or writes
//! the state of the real app, and the helpers here are the only copy of the
//! boilerplate that mounts a window on it.

use std::path::PathBuf;

use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext};

use crate::settings::views::storage::{self, Store};
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;

/// A home under the temporary folder, named after the test file that asks for
/// it, so two files in the same binary never share a store.
pub(crate) fn home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jondo-{tag}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    storage::use_home(&dir);
    dir
}

/// The component kit and the theme, installed once per test before a window
/// exists.
pub(crate) fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });
}

/// A window on `store`, ready to paint: the whole shell every view test mounts.
pub(crate) fn boot(cx: &mut TestAppContext, store: Store) -> (Entity<App>, &mut VisualTestContext) {
    init(cx);
    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();
    (app, cx)
}

/// One painted frame, with the scheduled work it was waiting on.
pub(crate) fn frame(cx: &mut VisualTestContext) {
    draw(cx);
    cx.run_until_parked();
}

/// A frame that leaves the work it scheduled to the test, for the assertions
/// about what a single draw did.
pub(crate) fn draw(cx: &mut VisualTestContext) {
    // Dispatch animation callbacks before drawing, as the platform frame loop does.
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

/// Where the element a selector names was painted.
pub(crate) fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not painted"))
}

/// A left click on the element a selector names, then a frame.
pub(crate) fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let center = bounds(cx, selector).center();
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(center, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    frame(cx);
}

/// The entity behind a registered field, focused in the current window.
pub(crate) fn focus(
    app: &Entity<App>,
    cx: &mut VisualTestContext,
    name: &'static str,
) -> Entity<gpui_kit::component::input::InputState> {
    let input = app.read_with(cx, |app, _| app.fields[name].clone());
    cx.update(|window, cx| input.update(cx, |state, cx| state.focus(window, cx)));
    input
}
