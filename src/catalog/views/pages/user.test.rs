use gpui::TestAppContext;

use crate::catalog::domain::Source;
use crate::library::domain::{Playlist, UserView};
use crate::settings::views::storage::Store;
use crate::shell::Route;
use crate::shell::views::support::{boot, click, frame, home};

#[gpui::test]
fn a_user_page_offers_the_generic_grid_and_list(cx: &mut TestAppContext) {
    home("user");
    let store = Store::load();

    let (app, cx) = boot(cx, store);
    frame(cx);

    app.update(cx, |this, cx| {
        this.catalog.update(cx, |catalog, _| {
            catalog.users.ready(
                "alice".to_owned(),
                UserView {
                    username: "alice".to_owned(),
                    name: "Alice".to_owned(),
                    image: None,
                    playlists: vec![Playlist {
                        id: "spotify:playlist:abc".to_owned(),
                        name: "Mix".to_owned(),
                        source: Source::Spotify,
                        track_count: 1,
                        ..Default::default()
                    }],
                },
            );
        });
        let route = Route::User("alice".to_owned());
        this.history.open(route.clone());
        this.route = route;
        this.ui.user_grid = true;
        cx.notify();
    });
    cx.run_until_parked();
    frame(cx);
    frame(cx);

    assert!(
        cx.debug_bounds("user-view-grid").is_some(),
        "the generic grid option must be there"
    );
    assert!(
        cx.debug_bounds("user-view-list").is_some(),
        "the generic list option must be there"
    );
    assert!(
        cx.debug_bounds("playlist-card-spotify:playlist:abc")
            .is_some(),
        "the grid must paint the playlist card"
    );

    click(cx, "user-view-list");
    assert!(
        cx.debug_bounds("playlist-row-spotify:playlist:abc")
            .is_some(),
        "the list must paint the playlist row"
    );
    let grid = cx.update(|_, cx| app.read(cx).ui.user_grid);
    assert!(!grid, "list must become the choice");
}
