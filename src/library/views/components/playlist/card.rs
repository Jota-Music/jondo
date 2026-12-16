use gpui::{Context, Div, Stateful};

use crate::library::domain::Playlist;
use crate::library::views::playlist;
use crate::shell::views::App;

pub(crate) fn tile(
    app: &mut App,
    cx: &mut Context<App>,
    item: &Playlist,
    width: f32,
    draggable: bool,
    shown: bool,
) -> Stateful<Div> {
    let props = playlist::card::Props {
        item,
        width,
        shown,
        saved: !item.is_local() && !item.liked() && app.is_saved(&item.id),
        playable: item.track_count > 0 || !item.songs.is_empty(),
        draggable,
        drag: super::drag_state(app, item, draggable),
        accent: app.accent,
    };
    let handlers = super::handlers(cx, item);
    playlist::card::tile(props, &mut app.covers, handlers)
}
