use std::rc::Rc;

use gpui::{Context, IntoElement, Window};

use crate::music::library::views::playlist::{card, row};
use crate::shared::music::domain::{Follow, Playlist};
use crate::shared::music::views::cover;
use crate::shared::ui::views::components::grid;
use crate::shared::ui::views::design::theme;
use crate::shell::app::{Filter, Jondo, SpotifyState};
use crate::shell::views::shelf::{self, Shelf};

use super::controls::controls;
use super::empty::empty;
use super::follow::{follow_row, follow_tile};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Library,
    Following,
}

pub fn show(app: &mut Jondo, window: &mut Window, cx: &mut Context<Jondo>) -> impl IntoElement {
    render(app, window, cx, Scope::Library)
}

pub fn following(
    app: &mut Jondo,
    window: &mut Window,
    cx: &mut Context<Jondo>,
) -> impl IntoElement {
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

pub(super) fn filter(app: &Jondo, scope: Scope) -> Filter {
    match scope {
        Scope::Library => app.ui.filter,
        Scope::Following => app.ui.following_filter,
    }
}

pub(super) fn set_filter(app: &mut Jondo, scope: Scope, value: Filter, cx: &gpui::App) {
    match scope {
        Scope::Library => app.ui.filter = value,
        Scope::Following => app.ui.following_filter = value,
    }

    app.persist(cx);
}

pub(super) fn grid(app: &Jondo, scope: Scope) -> bool {
    match scope {
        Scope::Library => app.ui.grid,
        Scope::Following => app.ui.following_grid,
    }
}

pub(super) fn set_grid(app: &mut Jondo, scope: Scope, value: bool) {
    match scope {
        Scope::Library => app.ui.grid = value,
        Scope::Following => app.ui.following_grid = value,
    }
}

fn render(
    app: &mut Jondo,
    window: &mut Window,
    cx: &mut Context<Jondo>,
    scope: Scope,
) -> impl IntoElement {
    let narrow = window.viewport_size().width < theme::unit(768.0);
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
        cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
            set_grid(app, scope, true);
            cx.notify();
        }),
        cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
            set_grid(app, scope, false);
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
            empty: Box::new(move |app, cx| empty(app, cx, scope)),
            count,
            grid,
            height,
            build: Box::new(move |app, cx, index| match (&items, grid) {
                (Items::Library(items), true) => items
                    .get(index)
                    .map(|item| card::tile(app, cx, item, cell, true, true).into_any_element()),
                (Items::Library(items), false) => items
                    .get(index)
                    .map(|item| row::show(app, cx, item, true, true).into_any_element()),
                (Items::Following(items), true) => items
                    .get(index)
                    .map(|item| follow_tile(app, cx, item, cell, true).into_any_element()),
                (Items::Following(items), false) => items
                    .get(index)
                    .map(|item| follow_row(app, cx, item, true).into_any_element()),
            }),
        },
    )
}
