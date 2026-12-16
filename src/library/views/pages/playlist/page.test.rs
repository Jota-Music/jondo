use gpui::TestAppContext;

use crate::catalog::domain::Song;
use crate::settings::views::storage::{LocalPlaylist, Store};
use crate::shell::Route;
use crate::shell::views::support::{boot, click, frame, home};

#[gpui::test]
fn pausing_from_the_header_keeps_the_playlist_where_it_is(cx: &mut TestAppContext) {
    home("playlist");
    let mut store = Store::load();
    let song = Song {
        id: "local:song:one".to_owned(),
        name: "One".to_owned(),
        duration: 180,
        ..Default::default()
    };
    store.playlists.push(LocalPlaylist {
        id: "local:pause".to_owned(),
        name: "Mix".to_owned(),
        songs: vec![song.clone()],
        modified: 0,
    });

    let (app, cx) = boot(cx, store);

    app.update(cx, |this, cx| {
        this.player.update(cx, |player, _| {
            player.queue.set(vec![song], 0);
            player.loaded = true;
            player.playing = true;
            player.duration = 180.0;
            player.progress = 42.0;
        });
        this.open(Route::Playlist("local:pause".to_owned()), cx);
        cx.notify();
    });
    cx.run_until_parked();
    frame(cx);

    click(cx, "page-play");

    let (playing, progress) = app.read_with(cx, |this, cx| {
        let player = this.player.read(cx);
        (player.playing, player.progress)
    });
    assert!(!playing, "the header should pause instead of restarting");
    assert_eq!(progress, 42.0, "pausing must not rewind the playlist");
}
