use crate::shell::Filter;
use crate::shell::views::App;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    Library,
    Following,
}

pub(crate) fn filter(app: &App, scope: Scope) -> Filter {
    match scope {
        Scope::Library => app.pages.shelf.filter,
        Scope::Following => app.pages.following.filter,
    }
}

pub(crate) fn set_filter(app: &mut App, scope: Scope, value: Filter, cx: &gpui::App) {
    match scope {
        Scope::Library => app.pages.shelf.filter = value,
        Scope::Following => app.pages.following.filter = value,
    }

    app.persist(cx);
}

pub(crate) fn grid(app: &App, scope: Scope) -> bool {
    match scope {
        Scope::Library => app.ui.grid,
        Scope::Following => app.ui.following_grid,
    }
}

pub(crate) fn set_grid(app: &mut App, scope: Scope, value: bool) {
    match scope {
        Scope::Library => app.ui.grid = value,
        Scope::Following => app.ui.following_grid = value,
    }
}
