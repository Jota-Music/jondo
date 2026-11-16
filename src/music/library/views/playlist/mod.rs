use gpui::{App, ClickEvent, Context, Entity, IntoElement, MouseDownEvent, MouseMoveEvent, Window};

use crate::music::track::views::actions;
use crate::shared::music::domain::Playlist;
use crate::shared::ui::views::components::hold;
use crate::shell::app::{Jondo, Route};
use crate::shell::views::menu::Menu;

pub(crate) mod card;
mod page;
pub(crate) mod row;

pub use page::{results, show, wire};
pub(crate) use page::{subtitle, title};

/// The shelf item gesture, shared by the card and the row: a press arms the
/// drag, a move reports the target, and a click opens the playlist unless the
/// drag already ate the mouse up.
pub(super) fn press(
    cx: &mut Context<Jondo>,
    id: &str,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let id = id.to_owned();
    cx.listener(move |app, _, _, cx| {
        app.ui.pressed_shelf = Some(id.clone());
        cx.notify();
    })
}

pub(super) fn over(
    cx: &mut Context<Jondo>,
    id: &str,
) -> impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static {
    let id = id.to_owned();
    cx.listener(move |app, event: &MouseMoveEvent, _, cx| {
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            return;
        }

        let Some(from) = app.ui.pressed_shelf.clone() else {
            return;
        };

        if from == id && app.ui.drag_shelf_from.is_none() {
            return;
        }

        if app.ui.drag_shelf_from.as_deref() == Some(from.as_str())
            && app.ui.drag_shelf_to.as_deref() == Some(id.as_str())
        {
            return;
        }

        app.ui.drag_shelf_from = Some(from);
        app.ui.drag_shelf_to = Some(id.clone());
        cx.notify();
    })
}

pub(super) fn open(
    cx: &mut Context<Jondo>,
    id: String,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |app, _, _, cx| {
        if app.ui.drag_shelf_from.is_some() {
            // The click stops the mouse up here, so the page never sees it:
            // settle the drag before swallowing the click.
            app.finish_drag(cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }

        app.open(Route::Playlist(id.clone()), cx);
        cx.notify();
    })
}

pub(super) fn context(
    cx: &mut Context<Jondo>,
    item: &Playlist,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let item = item.clone();
    cx.listener(move |app, event: &MouseDownEvent, _, cx| {
        let items = actions::shelf(app, &item, cx);
        app.menu = Some(Menu::context(event.position, None, items, 0.0));
        app.notify_shell(cx);
    })
}

pub(super) fn menu(entity: Entity<Jondo>, item: Playlist) -> impl IntoElement {
    hold::hold(move |position, _, cx| {
        entity.update(cx, |app, cx| {
            let items = actions::shelf(app, &item, cx);
            app.menu = Some(Menu::context(position, None, items, 0.0));
            app.notify_shell(cx);
        });
    })
}
