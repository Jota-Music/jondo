use gpui::{AnyElement, Context, Window};
use std::rc::Rc;

use crate::app::views::App;
use crate::app::views::library::playlist;
use crate::app::views::page;
use crate::music::domain::Playlist;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::hint;

pub(crate) fn playlists(
    app: &mut App,
    window: &Window,
    cx: &mut Context<App>,
    id: &str,
    items: &[Playlist],
) -> AnyElement {
    if items.is_empty() {
        return page::panel(hint::muted(t("No playlists.")));
    }

    let grid = app.ui.channel_grid;
    page::panel(playlist::results(
        app,
        window,
        cx,
        format!("channel-playlists:{id}"),
        "channel-playlists",
        Rc::new(items.to_vec()),
        grid,
    ))
}
