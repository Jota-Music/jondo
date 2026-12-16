//! A separate test process keeps the asynchronous writer and its home private.
mod support;
use gpui_pre as gpui;
use gpui::TestAppContext;
use jondo::settings::views::storage::Store;
use jondo::shell::Route;
use std::time::{Duration, Instant};
use support::{boot, click, frame, home};

fn persisted(ready: impl Fn(&Store) -> bool) -> Store {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let store = Store::load();
        if ready(&store) || Instant::now() >= deadline {
            return store;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The ambient background is a switch over the same store the rest of the app
/// writes: flipping it must reach the file, or the glow comes back on launch.
#[gpui::test]
fn the_ambient_background_switch_persists(cx: &mut TestAppContext) {
    home("ambient");
    let store = Store::load();
    assert!(store.backdrop, "the glow is on by default");

    let (app, cx) = boot(cx, store);

    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_resize(handle, gpui::size(gpui::px(390.0), gpui::px(844.0)));
    frame(cx);

    assert!(
        cx.debug_bounds("ambient-backdrop").is_some(),
        "the glow must paint behind the page"
    );
    assert!(
        cx.debug_bounds("ambient-dust").is_some(),
        "the field of motes rides over the glow"
    );

    // Settings scans the browsers on the blocking pool when it opens, so the
    // frame needs the parking mode the other settings test uses.
    cx.executor().allow_parking();
    app.update(cx, |this, cx| this.open(Route::Settings, cx));
    cx.run_until_parked();
    frame(cx);

    assert!(
        cx.debug_bounds("settings-item-0").is_some(),
        "the settings page should have painted"
    );

    // The list only builds the sections under the viewport, and the account and
    // language cards fill a phone's first screen.
    let at = gpui::point(gpui::px(195.0), gpui::px(400.0));
    for _ in 0..6 {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-400.0))),
            ..Default::default()
        });
        frame(cx);
    }

    assert!(
        cx.debug_bounds("settings-visuals").is_some(),
        "the visuals section belongs on the settings page"
    );

    // The knobs step from the number on screen, and each step lands in the
    // store: the buttons are not decoration around the field.
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(300.0))),
        ..Default::default()
    });
    frame(cx);

    let before = Store::load().glow;
    click(cx, "visuals-glow-increase");
    assert_eq!(
        persisted(|s| s.glow == before + 1).glow,
        before + 1,
        "the up button must raise the glow"
    );
    click(cx, "visuals-glow-decrease");
    assert_eq!(
        persisted(|s| s.glow == before).glow,
        before,
        "the down button must lower it back"
    );

    // The field only takes digits: a letter is refused before it reaches the
    // store, and the number on screen is left untouched.
    click(cx, "visuals-glow-input");
    let field = cx.update(|window, cx| {
        app.update(cx, |this, cx| {
            this.field("visuals-glow", "", "", window, cx)
        })
    });
    assert_eq!(
        field.read_with(cx, |state, _| state.selected_text().to_string()),
        before.to_string(),
        "a press must select the number so a keystroke replaces it"
    );
    cx.simulate_keystrokes("a");
    cx.run_until_parked();
    assert_eq!(
        app.read_with(cx, |this, cx| this.value("visuals-glow", cx)),
        before.to_string(),
        "a letter must not reach the field"
    );

    app.update(cx, |this, cx| {
        this.set_backdrop(false, cx);
        cx.notify();
    });
    frame(cx);

    assert!(
        cx.debug_bounds("ambient-backdrop").is_none(),
        "turning the switch off must drop the glow"
    );
    assert!(
        cx.debug_bounds("ambient-dust").is_none(),
        "the motes go with it"
    );
    assert!(
        !persisted(|s| !s.backdrop).backdrop,
        "the switch must survive a reload"
    );

    // With the glow off the knobs are inert: a press must not write a value
    // behind a setting that is not painting anything.
    let off = Store::load().glow;
    click(cx, "visuals-glow-increase");
    assert_eq!(
        Store::load().glow,
        off,
        "a disabled stepper must not change the store"
    );

    // The two knobs are percentages over the same store: each one holds the
    // range its field reads well in, so no keystroke can paint a glow away.
    app.update(cx, |this, cx| {
        this.set_glow(90, cx);
        this.set_mote(1, cx);
        cx.notify();
    });
    frame(cx);

    let store = persisted(|s| (s.glow, s.mote) == (50, 40));
    assert_eq!(
        (store.glow, store.mote),
        (50, 40),
        "a knob clamps to its own range"
    );
}
