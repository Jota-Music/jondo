use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};

use crate::library::domain::Playlist;
use crate::shared::ui::views::components::{grid, scroll};
use crate::shell::views::App;
use crate::shell::views::page;

use super::{card, row};

pub(crate) fn results(
    app: &mut App,
    window: &Window,
    cx: &mut Context<App>,
    key: impl Into<String>,
    id: &'static str,
    playlists: Rc<Vec<Playlist>>,
    grid: bool,
) -> AnyElement {
    let scroll = app.scroll(key);
    let cell = grid::cell(window);
    let count = playlists.len();
    let rows = page::grid(
        cx,
        window,
        id,
        &scroll,
        grid,
        cell,
        count,
        move |this, cx, index| {
            let playlist = playlists.get(index)?;
            Some(if grid {
                card::tile(this, cx, playlist, cell, false, true).into_any_element()
            } else {
                row::show(this, cx, playlist, false, true).into_any_element()
            })
        },
    );

    div()
        .relative()
        .flex_1()
        .h_full()
        .min_h(px(0.0))
        .child(rows)
        .child(scroll::bar("playlist", &scroll))
        .into_any_element()
}
