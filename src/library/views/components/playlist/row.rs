use gpui::{Context, Div, Stateful};

use crate::shell::views::App;
use crate::library::domain::Playlist;
use crate::library::views::playlist;

pub(crate) fn show(
    app: &mut App,
    cx: &mut Context<App>,
    item: &Playlist,
    draggable: bool,
    shown: bool,
) -> Stateful<Div> {
    let props = playlist::row::Props {
        item,
        shown,
        saved: !item.is_local() && !item.liked() && app.is_saved(&item.id),
        draggable,
        dragging: app.ui.drag_shelf_from.is_some(),
        highlight: app.ui.drag_shelf_to.as_deref() == Some(item.id.as_str())
            && app.ui.drag_shelf_from.as_deref() != Some(item.id.as_str()),
        accent: app.accent,
        binary: app.binary,
    };
    let handlers = super::handlers(cx, item);
    playlist::row::show(props, &mut app.covers, handlers)
}
