use gpui::{AnyElement, Context, Window};
use std::rc::Rc;

use crate::library::domain::Playlist;
use crate::library::views::components::playlist;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::hint;
use crate::shell::views::App;
use crate::shell::views::page;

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
