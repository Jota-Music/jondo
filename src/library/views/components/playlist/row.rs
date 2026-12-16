use gpui::{Context, Div, Stateful};

use crate::library::domain::Playlist;
use crate::library::views::playlist;
use crate::shell::views::App;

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
        drag: super::drag_state(app, item, draggable),
        accent: app.accent,
        binary: app.binary,
    };
    let handlers = super::handlers(cx, item);
    playlist::row::show(props, &mut app.covers, handlers)
}
