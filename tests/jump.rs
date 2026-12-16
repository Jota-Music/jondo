//! The jump pill floats over the queue and the song lists. Its hitbox must own
//! the pointer, or the row it covers keeps lighting its hover while the cursor
//! rests on the pill.

mod support;

use std::time::Instant;

use gpui_pre as gpui;
use gpui::{ElementId, Modifiers, TestAppContext};
use jondo::catalog::domain::Song;
use jondo::settings::views::storage::Store;
use jondo::shared::ui::views::components::hover;

use support::{boot, frame, home};

#[gpui::test]
fn the_pill_owns_the_pointer_instead_of_the_row_beneath_it(cx: &mut TestAppContext) {
    home("jump");
    let songs: Vec<Song> = (0..60)
        .map(|index| Song {
            id: format!("local:song-{index}"),
            name: format!("Song {index}"),
            duration: 120,
            ..Default::default()
        })
        .collect();

    let mut store = Store::load();
    store.queue = songs.clone();
    store.queue_index = 0;

    let (app, cx) = boot(cx, store);
    frame(cx);

    app.update(cx, |this, cx| this.open_queue(cx));
    frame(cx);
    app.update(cx, |this, cx| {
        this.scroll("queue")
            .scroll_to_item(59, gpui::ScrollStrategy::Top);
        cx.notify();
    });
    frame(cx);
    frame(cx);

    let pill = cx
        .debug_bounds("queue-jump")
        .expect("the playing row is out of view, so the pill must paint");
    cx.simulate_mouse_move(pill.center(), None, Modifiers::default());
    std::thread::sleep(std::time::Duration::from_millis(250));
    frame(cx);

    let lit: Vec<usize> = (0..songs.len())
        .filter(|index| {
            hover::value(
                &ElementId::Name(format!("queue-row-{index}").into()),
                Instant::now(),
            ) > 0.0
        })
        .collect();
    assert!(
        lit.is_empty(),
        "the cursor rests on the pill, so no row under it may keep its hover: {lit:?}"
    );
}
