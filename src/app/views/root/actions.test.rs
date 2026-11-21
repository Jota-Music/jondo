use std::path::PathBuf;

use gpui::{TestAppContext, VisualTestContext};

use crate::app::views::App;
use crate::app::{Order, Route};
use crate::music::domain::Song;
use crate::shared::storage::{LocalPlaylist, Store};
use crate::shared::ui::views::design::theme;

fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jondo-actions-{}", std::process::id()));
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

fn page(app: &mut App, cx: &mut gpui::Context<App>) {
    app.open(Route::Playlist("local:back".to_owned()), cx);
    cx.notify();
}

#[gpui::test]
fn escape_steps_to_the_previous_page(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(Store::load(), window, cx));
    cx.run_until_parked();
    app.update(cx, page);
    cx.run_until_parked();
    frame(cx);

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    assert_eq!(app.read_with(cx, |this, _| this.route.clone()), Route::Home);
}

#[gpui::test]
fn escape_closes_an_overlay_before_leaving_the_page(cx: &mut TestAppContext) {
    home();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(Store::load(), window, cx));
    cx.run_until_parked();
    app.update(cx, page);
    app.update(cx, |this, _| this.open_search());
    cx.run_until_parked();
    frame(cx);

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    let (route, search) = app.read_with(cx, |this, _| (this.route.clone(), this.ui.search_open));
    assert_eq!(route, Route::Playlist("local:back".to_owned()));
    assert!(!search, "back should collapse the search panel first");
}

#[gpui::test]
fn repeat_mode_survives_a_restart(cx: &mut TestAppContext) {
    home();
    let mut store = Store::load();
    store.repeat = "all".to_owned();

    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();

    assert_eq!(
        app.read_with(cx, |this, cx| this.player.read(cx).repeat),
        crate::music::domain::Repeat::All,
        "the saved repeat mode is restored"
    );

    app.update(cx, |this, cx| this.cycle_repeat(cx));
    assert_eq!(
        app.read_with(cx, |this, _| this.store.repeat.clone()),
        "one",
        "cycling the mode saves it"
    );
}

#[gpui::test]
fn stop_leaves_the_track_ready_to_start_over(cx: &mut TestAppContext) {
    home();
    let mut store = Store::load();
    store.queue = vec![Song {
        id: "local:song:one".to_owned(),
        name: "One".to_owned(),
        duration: 200,
        ..Default::default()
    }];
    store.queue_index = 0;

    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();
    app.update(cx, |this, cx| {
        this.player.update(cx, |player, _| {
            player.loaded = true;
            player.playing = true;
            player.progress = 42.0;
        });
        this.stop(cx);
    });

    let (playing, loaded, progress) = app.read_with(cx, |this, cx| {
        let player = this.player.read(cx);
        (player.playing, player.loaded, player.progress)
    });
    assert!(!playing, "stop ends playback");
    assert!(!loaded, "stop drops the loaded stream");
    assert_eq!(progress, 0.0, "stop rewinds to the start");
}

#[gpui::test]
fn the_header_plays_the_order_the_page_shows(cx: &mut TestAppContext) {
    home();
    let song = |id: &str, name: &str| Song {
        id: format!("local:song:{id}"),
        name: name.to_owned(),
        duration: 180,
        ..Default::default()
    };
    let songs = vec![
        song("one", "One"),
        song("two", "Two"),
        song("three", "Three"),
    ];
    let mut store = Store::load();
    store.playlists.push(LocalPlaylist {
        id: "local:order".to_owned(),
        name: "Mix".to_owned(),
        songs: songs.clone(),
        modified: 0,
    });

    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();

    let playing = |this: &App, cx: &gpui::App| this.player.read(cx).playing;
    let queue = |this: &App, cx: &gpui::App| -> Vec<String> {
        this.player
            .read(cx)
            .queue
            .songs
            .iter()
            .map(|song| song.id.clone())
            .collect()
    };

    // A reversed page owns the queue for the reversed order it lists: the
    // header pauses it instead of rebuilding it from the stored order.
    app.update(cx, |this, cx| {
        this.pages.playlist.order = Order::Reverse;
        this.player.update(cx, |player, _| {
            player.queue.set(songs.iter().rev().cloned().collect(), 0);
            player.loaded = true;
            player.playing = true;
            player.duration = 180.0;
            player.progress = 42.0;
        });
        this.toggle_playlist("local:order", cx);
    });
    assert!(!app.read_with(cx, playing), "the listed order is the queue");
    assert_eq!(
        app.read_with(cx, queue),
        vec!["local:song:three", "local:song:two", "local:song:one"],
        "the reversed page keeps its queue untouched"
    );

    // A filtered page owns only what it shows, so a queue of that subset is
    // still its own list.
    app.update(cx, |this, cx| {
        this.pages.playlist.order = Order::Added;
        this.pages.playlist.query = "tw".to_owned();
        this.player.update(cx, |player, _| {
            player.queue.set(vec![songs[1].clone()], 0);
            player.loaded = true;
            player.playing = true;
            player.duration = 180.0;
            player.progress = 42.0;
        });
        this.toggle_playlist("local:order", cx);
    });
    assert!(
        !app.read_with(cx, playing),
        "a filtered page owns its subset"
    );
    assert_eq!(
        app.read_with(cx, queue),
        vec!["local:song:two"],
        "the filtered page keeps its queue untouched"
    );
}

#[gpui::test]
fn space_types_into_a_focused_field(cx: &mut TestAppContext) {
    home();
    let mut store = Store::load();
    store.playlists.push(LocalPlaylist {
        id: "local:typing".to_owned(),
        name: "Mix".to_owned(),
        songs: vec![Song {
            id: "local:song:one".to_owned(),
            name: "One".to_owned(),
            ..Default::default()
        }],
        modified: 0,
    });

    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (app, cx) = cx.add_window_view(|window, cx| App::boot(store, window, cx));
    cx.run_until_parked();
    app.update(cx, |this, cx| {
        this.open(Route::Playlist("local:typing".to_owned()), cx);
        cx.notify();
    });
    cx.run_until_parked();
    frame(cx);

    let field = app.read_with(cx, |this, _| this.fields["playlist-search"].clone());
    cx.update(|window, cx| field.update(cx, |state, cx| state.focus(window, cx)));
    frame(cx);

    cx.simulate_keystrokes("space");
    cx.run_until_parked();

    assert_eq!(
        field.read_with(cx, |state, _| state.value().to_string()),
        " ",
        "space must reach the field instead of toggling playback"
    );
}
