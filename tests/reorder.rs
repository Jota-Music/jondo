//! A reorder drag starts on a pressed row and retargets as the pointer moves
//! over the list. Returning to the item being dragged must make it the target
//! again, so releasing there drops nothing and ends the drag.

mod support;

use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};
use jondo::catalog::domain::Song;
use jondo::settings::views::storage::{LocalPlaylist, Store};
use jondo::shell::views::App;

use support::{boot, frame, home};

fn center(cx: &mut VisualTestContext, selector: String) -> gpui::Point<gpui::Pixels> {
    let selector: &'static str = Box::leak(selector.into_boxed_str());
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not painted"))
        .center()
}

fn names(app: &gpui::Entity<App>, cx: &mut VisualTestContext) -> Vec<String> {
    app.update(cx, |this, cx| {
        this.shelf(cx)
            .iter()
            .map(|playlist| playlist.name.clone())
            .collect()
    })
}

#[gpui::test]
fn returning_to_the_dragged_card_keeps_the_order(cx: &mut TestAppContext) {
    home("reorder");
    let mut store = Store::load();
    for name in ["one", "two", "three"] {
        store.playlists.push(LocalPlaylist {
            id: format!("local:{name}"),
            name: name.to_owned(),
            songs: Vec::new(),
            modified: 0,
        });
    }

    let (app, cx) = boot(cx, store);
    frame(cx);

    let one = center(cx, "playlist-card-local:one".to_owned());
    let target = support::bounds(cx, "playlist-card-local:two");
    let two = target.center();

    cx.simulate_mouse_down(one, MouseButton::Left, Modifiers::default());
    let offset = |dx| one + gpui::point(gpui::px(dx), gpui::px(0.0));
    cx.simulate_mouse_move(offset(3.0), MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(!app.read_with(cx, |this, _| this.dragging()));
    cx.simulate_mouse_move(offset(4.0), MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(app.read_with(cx, |this, _| this.dragging()));
    assert!(cx.debug_bounds("shelf-drop-ring").is_none());

    cx.simulate_mouse_move(two, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(
        app.read_with(cx, |this, _| this.dragging()),
        "moving over another card must start the drag"
    );

    assert_eq!(support::bounds(cx, "shelf-drop-ring"), target);
    assert_eq!(support::bounds(cx, "playlist-card-local:two"), target);
    cx.simulate_mouse_move(one, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(cx.debug_bounds("shelf-drop-ring").is_none());
    cx.simulate_mouse_up(one, MouseButton::Left, Modifiers::default());
    frame(cx);

    assert!(
        !app.read_with(cx, |this, _| this.dragging()),
        "releasing must end the drag"
    );
    assert!(
        cx.debug_bounds("shelf-rows").is_some(),
        "dropping a card must stay on the shelf instead of opening the card under the pointer"
    );
    assert_eq!(
        names(&app, cx),
        ["one", "two", "three"],
        "dropping a card back where it started must not reorder"
    );
}

#[gpui::test]
fn compact_playlist_drop_marks_the_whole_row_and_clears_on_release(cx: &mut TestAppContext) {
    home("reorder-list");
    let mut store = Store::load();
    for name in ["one", "two"] {
        store.playlists.push(LocalPlaylist {
            id: format!("local:{name}"),
            name: name.to_owned(),
            songs: Vec::new(),
            modified: 0,
        });
    }
    let (app, cx) = boot(cx, store);
    frame(cx);
    support::click(cx, "shelf-view-list");
    let one = support::bounds(cx, "playlist-row-local:one");
    let two = support::bounds(cx, "playlist-row-local:two");
    cx.simulate_mouse_down(one.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(two.center(), MouseButton::Left, Modifiers::default());
    frame(cx);
    assert_eq!(support::bounds(cx, "shelf-drop-ring"), two);
    assert_eq!(support::bounds(cx, "playlist-row-local:one"), one);
    cx.simulate_mouse_up(two.center(), MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(cx.debug_bounds("shelf-drop-ring").is_none());
    assert_eq!(names(&app, cx), ["two", "one"]);
}

#[gpui::test]
fn returning_to_the_dragged_queue_row_ends_the_drag(cx: &mut TestAppContext) {
    home("reorder");
    let mut store = Store::load();
    for name in ["one", "two", "three"] {
        store.queue.push(Song {
            id: format!("local:{name}"),
            name: name.to_owned(),
            duration: 180,
            ..Default::default()
        });
    }

    let (app, cx) = boot(cx, store);
    app.update(cx, |this, cx| this.open_queue(cx));
    for _ in 0..3 {
        frame(cx);
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    frame(cx);

    let one = center(cx, "queue-row-0".to_owned());
    let two = center(cx, "queue-row-1".to_owned());

    cx.simulate_mouse_down(one, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(two, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(
        app.read_with(cx, |this, _| this.dragging()),
        "moving over another row must start the drag"
    );

    cx.simulate_mouse_move(one, MouseButton::Left, Modifiers::default());
    frame(cx);
    cx.simulate_mouse_up(one, MouseButton::Left, Modifiers::default());
    frame(cx);

    assert!(
        !app.read_with(cx, |this, _| this.dragging()),
        "dropping a row back where it started must end the drag"
    );
}

#[gpui::test]
fn a_selected_queue_row_still_drags(cx: &mut TestAppContext) {
    home("reorder");
    let mut store = Store::load();
    for name in ["one", "two", "three"] {
        store.queue.push(Song {
            id: format!("local:{name}"),
            name: name.to_owned(),
            duration: 180,
            ..Default::default()
        });
    }

    let (app, cx) = boot(cx, store);
    app.update(cx, |this, cx| this.open_queue(cx));
    for _ in 0..3 {
        frame(cx);
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    frame(cx);

    let one = center(cx, "queue-row-0".to_owned());
    let three = center(cx, "queue-row-2".to_owned());

    cx.simulate_mouse_down(one, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(one, MouseButton::Left, Modifiers::default());
    frame(cx);

    cx.simulate_mouse_down(one, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(three, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(
        app.read_with(cx, |this, _| this.dragging()),
        "a row the click already selected must still start a drag"
    );

    cx.simulate_mouse_up(three, MouseButton::Left, Modifiers::default());
    frame(cx);
    assert!(
        !app.read_with(cx, |this, _| this.dragging()),
        "dropping a selected row must end the drag"
    );
}
