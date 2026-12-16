//! The window edge belongs to the window, never to the surface drawn over it.
//!
//! An open sheet covers the whole window with its scrim, and the edge strip is
//! the only way to resize a client-decorated window. When the press was read
//! from the hit-test tree, whichever element was painted last took the drag,
//! and a modal could swallow a resize on the edge it covered.

mod support;

use std::time::Duration;

use gpui_pre as gpui;
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};
use jondo::settings::views::storage::Store;

use support::{boot as mount, click, frame, home};

/// The sheet only leaves the tree once the real exit animation is over, so the
/// frame that takes it down needs real time, not simulated time.
fn settle(cx: &mut VisualTestContext) {
    std::thread::sleep(Duration::from_millis(350));
    for _ in 0..8 {
        frame(cx);
    }
}

fn boot(cx: &mut TestAppContext) -> &mut VisualTestContext {
    home("edges");
    let (_, cx) = mount(cx, Store::load());
    frame(cx);
    cx
}

fn open_sheet(cx: &mut VisualTestContext) {
    click(cx, "filter-local");
    click(cx, "new-playlist");
    assert!(
        cx.debug_bounds("create-submit").is_some(),
        "the sheet opens"
    );
}

#[gpui::test]
fn a_press_on_the_scrim_dismisses_the_sheet(cx: &mut TestAppContext) {
    let cx = boot(cx);
    open_sheet(cx);

    cx.simulate_mouse_down(
        gpui::point(gpui::px(20.0), gpui::px(400.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        gpui::point(gpui::px(20.0), gpui::px(400.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    settle(cx);

    assert!(
        cx.debug_bounds("create-submit").is_none(),
        "a press away from the dialog still dismisses it"
    );
}

#[gpui::test]
fn every_window_edge_resizes_with_a_sheet_open(cx: &mut TestAppContext) {
    let cx = boot(cx);
    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_resize(handle, gpui::size(gpui::px(390.0), gpui::px(844.0)));
    frame(cx);
    open_sheet(cx);

    for at in [
        gpui::point(gpui::px(388.0), gpui::px(400.0)),
        gpui::point(gpui::px(2.0), gpui::px(400.0)),
        gpui::point(gpui::px(195.0), gpui::px(842.0)),
        gpui::point(gpui::px(195.0), gpui::px(2.0)),
        gpui::point(gpui::px(388.0), gpui::px(842.0)),
    ] {
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        frame(cx);
    }
    settle(cx);

    assert!(
        cx.debug_bounds("create-submit").is_some(),
        "the window edge owns the press while a sheet is open"
    );
}
