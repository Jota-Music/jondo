use std::rc::Rc;

use gpui::{Context, IntoElement, Window, px};

use crate::catalog::views::cover;
use crate::library::domain::{Follow, Playlist};
use crate::library::views::components::playlist::{card, row};
use crate::shared::ui::views::components::grid;
use crate::shell::views::App;
use crate::shell::views::shelf::{self, Shelf};
use crate::shell::{Filter, SpotifyState};

use crate::library::views::components::shelf::controls::controls;
use crate::library::views::components::shelf::empty::empty;
use crate::library::views::components::shelf::follow::{follow_row, follow_tile};
use crate::library::views::components::shelf::{Scope, filter, grid, set_grid};

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> impl IntoElement {
    render(app, window, cx, Scope::Library)
}

pub fn following(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> impl IntoElement {
    render(app, window, cx, Scope::Following)
}

enum Items {
    Library(Rc<Vec<Playlist>>),
    Following(Rc<Vec<Follow>>),
}

impl Items {
    fn is_empty(&self) -> bool {
        match self {
            Self::Library(items) => items.is_empty(),
            Self::Following(items) => items.is_empty(),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Library(items) => items.len(),
            Self::Following(items) => items.len(),
        }
    }
}

fn render(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    scope: Scope,
) -> impl IntoElement {
    let narrow = window.viewport_size().width < px(768.0);
    let filter = filter(app, scope);
    let grid = grid(app, scope);
    let items = match scope {
        Scope::Library => Items::Library(app.shelf(cx)),
        Scope::Following => Items::Following(app.following_page(cx)),
    };

    let loading = {
        let library = app.library.read(cx);
        match scope {
            Scope::Library => {
                app.settings.read(cx).spotify == SpotifyState::Connecting
                    || (library.load.loading && matches!(filter, Filter::All | Filter::Spotify))
            }
            Scope::Following => library.following.loading && items.is_empty(),
        }
    };

    let count = items.len();
    let cell = shelf::cell(window);
    let height = if grid { cover::tile_height(cell) } else { 52.0 };
    let view = grid::toggle(
        "shelf-view",
        grid,
        if narrow { 40.0 } else { 32.0 },
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            set_grid(this, scope, true);
            cx.notify();
        }),
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
            set_grid(this, scope, false);
            cx.notify();
        }),
    );

    let bar = controls(app, cx, narrow, scope);

    shelf::show(
        app,
        window,
        cx,
        Shelf {
            key: match scope {
                Scope::Library => "shelf",
                Scope::Following => "following",
            },
            left: Some(bar.into_any_element()),
            right: Some(view.into_any_element()),
            loading,
            empty: Box::new(move |this, cx| empty(this, cx, scope)),
            count,
            grid,
            height,
            build: Box::new(move |this, cx, index| match (&items, grid) {
                (Items::Library(items), true) => items
                    .get(index)
                    .map(|item| card::tile(this, cx, item, cell, true, true).into_any_element()),
                (Items::Library(items), false) => items
                    .get(index)
                    .map(|item| row::show(this, cx, item, true, true).into_any_element()),
                (Items::Following(items), true) => items
                    .get(index)
                    .map(|item| follow_tile(this, cx, item, cell, true).into_any_element()),
                (Items::Following(items), false) => items
                    .get(index)
                    .map(|item| follow_row(this, cx, item, true).into_any_element()),
            }),
        },
    )
}
