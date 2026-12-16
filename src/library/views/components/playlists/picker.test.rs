use gpui::TestAppContext;

use crate::catalog::domain::Song;
use crate::settings::views::storage::Store;
use crate::shell::views::support::{boot, focus, frame, home};

#[gpui::test]
fn enter_creates_the_playlist_and_adds_the_selection(cx: &mut TestAppContext) {
    home("picker");
    let (app, cx) = boot(cx, Store::load());
    frame(cx);

    app.update(cx, |this, cx| {
        this.ui.picker = Some(vec![Song {
            id: "local:song:enter".to_owned(),
            name: "Enter".to_owned(),
            ..Default::default()
        }]);
        cx.notify();
    });
    cx.run_until_parked();
    frame(cx);

    cx.update(|window, cx| {
        app.update(cx, |this, cx| {
            this.set_field("picker-name", "Typed", window, cx)
        });
    });
    focus(&app, cx, "picker-name");
    frame(cx);

    cx.simulate_keystrokes("enter");
    cx.run_until_parked();

    app.read_with(cx, |this, _| {
        let playlist = this
            .store
            .playlists
            .iter()
            .find(|playlist| playlist.name == "Typed")
            .expect("Enter must create the named playlist");
        assert!(
            playlist
                .songs
                .iter()
                .any(|song| song.id == "local:song:enter"),
            "the selected song must land in the new playlist"
        );
        assert!(
            this.ui.closing.is_some(),
            "the sheet must close after adding"
        );
    });
}
