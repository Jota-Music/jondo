use gpui::{Context, Div, Stateful};

use crate::shell::views::App;
use crate::library::domain::Playlist;
use crate::library::views::playlist;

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
        highlight: app.ui.drag_shelf_to.as_deref() == Some(item.id.as_str())
            && app.ui.drag_shelf_from.as_deref() != Some(item.id.as_str()),
        accent: app.accent,
    };
    let handlers = super::handlers(cx, item);
    playlist::card::tile(props, &mut app.covers, handlers)
}
