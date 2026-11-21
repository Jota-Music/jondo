//! What the shell repaints, and what it leaves alone: a motion frame, a
//! shell-only change or a hover on the chrome keeps the cached page. A page
//! change or a fade that lives in the page repaints it.

use std::path::PathBuf;

use gpui::{ElementId, Focusable as _, TestAppContext, VisualTestContext, px};

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::root::motion;
use crate::music::domain::Room;
use crate::shared::storage::{LocalPlaylist, Store};
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::{self, Scope};
use crate::shared::ui::views::design::theme;

fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jondo-render-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    crate::shared::storage::use_home(&dir);
    dir
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

fn shelf() -> Store {
    let mut store = Store::load();
    for index in 0..3 {
        store.playlists.push(LocalPlaylist {
            id: format!("local:mix-{index}"),
            name: format!("Mix {index}"),
            songs: Vec::new(),
            modified: 0,
        });
    }

    store
}

#[gpui::test]
fn a_page_hover_paints_a_motion_frame(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    // A notify raised while the page is being drawn lands in the next frame, so
    // the first motion frame settles the pending paint and the second one must
    // keep the cached page.
    motion::note();
    frame(cx);
    let settled = app.update(cx, |this, _| this.covers.page_frames());
    motion::note();
    frame(cx);
    assert_eq!(
        app.update(cx, |this, _| this.covers.page_frames()),
        settled,
        "a motion frame with nothing moving in the page must keep the cached page"
    );

    // A fade in the page must repaint it on the very same kind of frame.
    hover::set(
        &ElementId::Name("filter-youtube".into()),
        true,
        std::time::Instant::now(),
        false,
    );
    assert!(hover::running(), "the fade must be in flight");
    // A notify raised during the page's own draw lands in the next frame, so
    // the second motion frame is the one that proves the first one asked for a
    // page paint.
    motion::note();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    motion::note();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert_eq!(
        app.update(cx, |this, _| this.covers.page_frames()),
        settled + 1,
        "a hover fade lives in the page, so a motion frame must repaint it"
    );
}

#[gpui::test]
fn a_shell_notify_keeps_the_cached_page(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    // A notify raised while the page is being drawn lands in the next frame,
    // so settle the pending paint before taking the baseline.
    motion::note();
    frame(cx);
    let before = app.update(cx, |this, _| this.covers.page_frames());
    app.update(cx, |this, cx| this.notify_shell(cx));
    draw(cx);
    let after = app.update(cx, |this, _| this.covers.page_frames());
    assert_eq!(
        after, before,
        "a shell-only change must leave the route page cached"
    );
}

#[gpui::test]
fn a_shell_hover_keeps_the_cached_page(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    motion::note();
    frame(cx);
    let settled = app.update(cx, |this, _| this.covers.page_frames());
    let id = ElementId::Name("shell-hover".into());
    hover::set_in(Scope::App, &id, true, std::time::Instant::now(), false);
    cx.update(|_, cx| paint::paint(Scope::App, cx));

    motion::note();
    draw(cx);
    motion::note();
    draw(cx);
    assert_eq!(
        app.update(cx, |this, _| this.covers.page_frames()),
        settled,
        "a fade on the chrome must not repaint the page under it"
    );
}

#[gpui::test]
fn a_paint_from_inside_an_app_update_is_deferred(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);

    // A hover declared with `cx.listener` runs while the app is already being
    // updated. The painter must defer instead of updating the same entity.
    app.update(cx, |_, cx| paint::paint(Scope::Page, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn a_page_paint_repaints_only_the_page(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    motion::note();
    frame(cx);
    let before = app.update(cx, |this, _| this.covers.page_frames());
    app.update(cx, |this, cx| this.paint_page(cx));
    draw(cx);
    let after = app.update(cx, |this, _| this.covers.page_frames());
    assert!(after > before, "the page must repaint");
}

/// A phone-sized window, which is the layout the sheet's own touch paths live
/// in: above 640px the sheet is a desktop dialog and takes none of them.
fn phone(cx: &mut VisualTestContext) {
    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_resize(handle, gpui::size(gpui::px(390.0), gpui::px(844.0)));
    frame(cx);
}

fn touch(cx: &mut VisualTestContext, phase: gpui::TouchPhase, at: gpui::Point<gpui::Pixels>) {
    cx.simulate_event(gpui::TouchEvent {
        id: gpui::TouchId(1),
        phase,
        position: at,
        ..Default::default()
    });
}

fn pan(cx: &mut VisualTestContext, from: gpui::Point<gpui::Pixels>, to: gpui::Point<gpui::Pixels>) {
    touch(cx, gpui::TouchPhase::Started, from);
    touch(cx, gpui::TouchPhase::Moved, to);
}

#[gpui::test]
fn a_pan_inside_a_sheet_is_a_motion_frame(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    phone(cx);

    app.update(cx, |this, cx| {
        this.ui.create_open = true;
        cx.notify();
    });
    frame(cx);
    frame(cx);

    let from = gpui::point(gpui::px(195.0), gpui::px(600.0));
    let to = gpui::point(gpui::px(195.0), gpui::px(540.0));

    // The first touch of a session flips the window's input modality, and that
    // refresh ignores every cache. Spend it before the pan is judged.
    touch(cx, gpui::TouchPhase::Started, from);
    touch(cx, gpui::TouchPhase::Cancelled, from);
    frame(cx);
    motion::took();

    // A finger panning inside the modal. The scrim covers the route, so the
    // frame only moves the sheet or scrolls its body: saying so is what keeps
    // the page behind the scrim out of it.
    pan(cx, from, to);

    assert!(
        motion::took(),
        "a pan inside a sheet must mark the frame as motion, or the route behind the scrim is rebuilt on every sample"
    );
}

#[gpui::test]
fn a_sheet_takes_itself_down_once_the_exit_is_done(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    phone(cx);

    app.update(cx, |this, cx| {
        this.ui.create_open = true;
        cx.notify();
    });
    frame(cx);
    assert!(
        cx.debug_bounds("create-submit").is_some(),
        "the sheet paints its body"
    );

    app.update(cx, |this, cx| {
        this.ui.closing = Some(std::time::Instant::now());
        cx.notify();
    });
    frame(cx);
    assert!(
        cx.debug_bounds("create-submit").is_some(),
        "a closing sheet stays mounted for its exit"
    );

    // The clock no longer wakes for a closing sheet: the sheet asks for its own
    // frames, so nothing but the frame after the exit takes it down.
    std::thread::sleep(crate::app::views::sheet::DURATION + std::time::Duration::from_millis(40));
    frame(cx);
    frame(cx);
    assert!(
        cx.debug_bounds("create-submit").is_none(),
        "the sheet leaves once the caller's mount window is over"
    );
}

#[gpui::test]
fn a_sheet_keeps_inside_the_strip_a_keyboard_leaves(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    phone(cx);

    app.update(cx, |this, cx| {
        this.rooms.update(cx, |rooms, _| {
            rooms.show = true;
            rooms.relay = "http://relay".to_owned();
        });
        cx.notify();
    });
    frame(cx);
    frame(cx);

    // The keyboard takes the bottom of the window: the sheet must recompute the
    // strip it is laid on instead of keeping its size from the taller window.
    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_resize(handle, gpui::size(gpui::px(390.0), gpui::px(300.0)));
    frame(cx);
    std::thread::sleep(crate::app::views::sheet::DURATION + std::time::Duration::from_millis(40));
    frame(cx);
    frame(cx);

    let sheet = cx.debug_bounds("sheet-panel").expect("the sheet paints");
    let top = px(theme::HEADER_HEIGHT).as_f32();
    let bottom = 300.0 - px(theme::NAV_HEIGHT).as_f32();
    assert!(
        sheet.origin.y.as_f32() >= top,
        "the sheet must start below the header: {sheet:?}"
    );
    assert!(
        sheet.bottom().as_f32() <= bottom,
        "the sheet must end above the phone navigation: {sheet:?}"
    );
}

#[gpui::test]
fn a_dialog_drags_by_its_own_surface(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    // The default window is wide, so the sheet is the centred dialog and its
    // mouse drag is the path under test.
    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);

    app.update(cx, |this, cx| {
        this.ui.create_open = true;
        cx.notify();
    });
    frame(cx);
    frame(cx);

    let button = cx
        .debug_bounds("create-submit")
        .expect("the dialog paints its body");
    let start = button.center() - gpui::point(gpui::px(0.0), gpui::px(40.0));

    cx.simulate_mouse_down(start, gpui::MouseButton::Left, gpui::Modifiers::default());
    for step in 1..=6 {
        let at = start + gpui::point(gpui::px(0.0), gpui::px(20.0 * step as f32));
        cx.simulate_mouse_move(at, gpui::MouseButton::Left, gpui::Modifiers::default());
    }
    frame(cx);

    let pulled = cx
        .debug_bounds("create-submit")
        .expect("a dragged dialog keeps painting its body");
    let travel = pulled.top() - button.top();
    assert!(
        travel > gpui::px(80.0) && travel < gpui::px(140.0),
        "the dialog must follow the pointer: {button:?} -> {pulled:?}"
    );

    cx.simulate_mouse_up(
        start + gpui::point(gpui::px(0.0), gpui::px(120.0)),
        gpui::MouseButton::Left,
        gpui::Modifiers::default(),
    );
    assert!(
        app.update(cx, |this, _| this.ui.closing.is_some()),
        "releasing past the close line must dismiss the dialog"
    );
}

#[gpui::test]
fn a_new_room_starts_on_a_code_and_enter_saves_it(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);

    app.update(cx, |this, cx| {
        this.rooms.update(cx, |rooms, _| {
            rooms.relay = "http://relay.invalid".to_owned()
        });
    });

    cx.update(|window, cx| app.update(cx, |this, cx| this.create_room(window, cx)));
    cx.run_until_parked();
    frame(cx);
    let code = app.read_with(cx, |this, cx| this.rooms.read(cx).draft_code.clone());
    assert_eq!(code.len(), 6, "a new room starts on a generated code");
    assert!(
        app.read_with(cx, |this, cx| this.rooms.read(cx).show),
        "creating opens the panel"
    );
    assert!(
        cx.update(
            |window, cx| app.read_with(cx, |this, cx| this.fields["room-code"]
                .read(cx)
                .focus_handle(cx)
                .is_focused(window))
        ),
        "the panel opens ready to type the code"
    );

    // The generate action and the password eye are the same trailing glyph at
    // the same inset, or the two fields read as misaligned.
    let eye = cx
        .debug_bounds("secret-reveal")
        .expect("the password eye paints");
    let generate = cx
        .debug_bounds("rooms-generate")
        .expect("the generate action paints");
    assert_eq!(
        eye.center().x,
        generate.center().x,
        "the trailing icons must line up"
    );

    cx.update(|window, cx| {
        app.update(cx, |this, cx| {
            this.set_field("room-code", &code, window, cx);
            this.submit_room(cx);
        });
    });
    assert!(
        app.read_with(cx, |this, _| this
            .store
            .rooms
            .iter()
            .any(|room| room.code == code)),
        "Enter registers the room on the shelf"
    );
    assert!(
        app.read_with(cx, |this, _| this.ui.closing.is_some()),
        "Enter closes the panel"
    );

    // Reopening starts from the room in session, never from the code the last
    // visit typed.
    app.update(cx, |this, cx| {
        this.store.rooms.clear();
        this.rooms
            .update(cx, |rooms, _| rooms.draft_code = "stale".to_owned());
    });
    cx.update(|window, cx| app.update(cx, |this, cx| this.open_rooms(window, cx)));
    assert!(
        app.read_with(cx, |this, cx| this.rooms.read(cx).draft_code.is_empty()),
        "the panel must not reopen a stale code"
    );
}

#[gpui::test]
fn a_shelf_keeps_the_bar_insets_it_shares(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (_app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    let pane = cx
        .debug_bounds("shelf-pane")
        .expect("the shelf paints its pane");
    let bar = cx
        .debug_bounds("shelf-bar")
        .expect("the shelf paints its bar");
    let filter = cx
        .debug_bounds("filter-all")
        .expect("the bar paints its sources");

    // The shelf keeps one padding for the bar and the cards: 12 around, and the
    // source switcher's own 1px border sits between that and its first segment.
    let left = filter.left() - pane.left();
    assert!(
        (left - px(13.0)).abs() <= gpui::px(1.0),
        "the shelf keeps its 12 on the left: {left:?}"
    );
    let top = filter.top() - pane.top();
    assert!(
        (top - px(12.0)).abs() <= gpui::px(1.0),
        "the bar sits on the shelf's 12: {top:?}"
    );
    let bar_top = bar.top() - pane.top();
    assert!(
        (bar_top - px(12.0)).abs() <= gpui::px(1.0),
        "the bar starts at the shelf's padding, not at its edge: {bar_top:?}"
    );

    // The scrolling body reaches 4 into the shelf's padding, so the thumb sits
    // closer to the frame instead of floating in the inset.
    let rows = cx
        .debug_bounds("shelf-rows")
        .expect("the shelf paints its rows");
    let reach = pane.right() - rows.right();
    assert!(
        (reach - px(8.0)).abs() <= gpui::px(1.0),
        "the rows keep 8 from the frame after reaching past the padding: {reach:?}"
    );
}

#[gpui::test]
fn the_rooms_page_uses_the_shared_shelf(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(shelf(), window, cx));
    cx.run_until_parked();
    frame(cx);

    app.update(cx, |this, cx| {
        this.rooms.update(cx, |rooms, _| {
            rooms.relay = "http://relay.invalid".to_owned();
            // The relay is already being probed, so opening the page does not
            // schedule a request a test would have to wait on.
            rooms.checking = true;
        });
        this.open(Route::Rooms, cx);
    });
    cx.run_until_parked();
    frame(cx);

    assert!(
        cx.debug_bounds("rooms-pane").is_some(),
        "the rooms page paints through the shared shelf"
    );
    assert!(
        cx.debug_bounds("rooms-bar").is_none(),
        "the bar waits for rows while the hint carries the action"
    );
}

#[gpui::test]
fn the_rooms_shelf_switches_between_cards_and_rows(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let mut store = shelf();
    store.rooms.push(Room {
        id: "room-1".to_owned(),
        code: "party-42".to_owned(),
        relay_url: "http://relay.invalid".to_owned(),
        name: "Casa".to_owned(),
        ..Room::default()
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();
    frame(cx);

    app.update(cx, |this, cx| {
        this.rooms.update(cx, |rooms, _| {
            rooms.relay = "http://relay.invalid".to_owned();
            rooms.checking = true;
            // The shelf polls the saved rooms while it is mounted; a fresh read
            // keeps the test off the network.
            rooms.status_at = Some(std::time::Instant::now());
        });
        this.open(Route::Rooms, cx);
    });
    cx.run_until_parked();
    frame(cx);

    let card = cx
        .debug_bounds("room-card-room-1")
        .expect("the shelf paints the room as a card");
    let toggle = cx
        .debug_bounds("rooms-view-list")
        .expect("the shelf paints the layout switch");

    let at = toggle.center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::default());
    cx.run_until_parked();
    frame(cx);

    let row = cx
        .debug_bounds("room-card-room-1")
        .expect("the shelf paints the room as a row in list view");
    assert!(
        row.size.height < card.size.height,
        "the list drops the card's label below the artwork: {:?} vs {:?}",
        row.size.height,
        card.size.height
    );
    assert!(
        (row.size.height - px(52.0)).abs() <= gpui::px(1.0),
        "a room row keeps the shelf's 52: {:?}",
        row.size.height
    );
}
