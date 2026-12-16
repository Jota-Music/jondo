use std::rc::Rc;

use gpui::{ClickEvent, Context, MouseDownEvent, Pixels, Point, Window};

use crate::library::domain::Playlist;
use crate::library::views::playlist;
use crate::library::views::track::actions;
use crate::shared::ui::views::reorder::ShelfDrag;
use crate::shell::views::App;
use crate::shell::views::drag;
use crate::shell::views::menu::Menu;

pub(crate) mod card;
pub(crate) mod results;
pub(crate) mod row;

pub(crate) use results::results;

fn drag_state(app: &App, item: &Playlist, draggable: bool) -> ShelfDrag {
    if !draggable {
        return ShelfDrag::Idle;
    }
    ShelfDrag::new(
        &item.id,
        app.ui.drag_shelf_from.as_deref(),
        app.ui.drag_shelf_to.as_deref(),
    )
}

/// Every pointer event a playlist card and row answer, bound to the app that
/// owns the shelf. The layout itself lives in the library feature.
pub(crate) fn handlers(cx: &Context<App>, item: &Playlist) -> playlist::Handlers {
    playlist::Handlers {
        play: Rc::new(cx.listener({
            let id = item.id.clone();
            move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.play_playlist(&id, cx);
                cx.notify();
            }
        })),
        save: Rc::new(cx.listener({
            let item = item.clone();
            move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.toggle_saved(&item, cx);
                cx.notify();
            }
        })),
        remove: Rc::new(cx.listener({
            let id = item.id.clone();
            move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.open_modal();
                this.ui.confirm = Some(id.clone());
                cx.notify();
            }
        })),
        open: Rc::new(open(cx, item.id.clone())),
        press: Rc::new(drag::arm(cx, &item.id, |app| &mut app.ui.pressed_shelf)),
        over: Rc::new(drag::target(
            cx,
            &item.id,
            |app| &mut app.ui.pressed_shelf,
            |app| &mut app.ui.drag_shelf_from,
            |app| &mut app.ui.drag_shelf_to,
        )),
        context: Rc::new(context(cx, item)),
        hold: Rc::new(hold(cx, item)),
    }
}

fn open(
    cx: &Context<App>,
    id: String,
) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |this, _, _, cx| {
        if this.ui.drag_shelf_from.is_some() {
            // The click stops the mouse up here, so the page never sees it:
            // settle the drag before swallowing the click.
            this.finish_drag(cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }

        this.open(crate::shell::Route::Playlist(id.clone()), cx);
        cx.notify();
    })
}

fn context(
    cx: &Context<App>,
    item: &Playlist,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let item = item.clone();
    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
        let items = actions::shelf(this, &item, cx);
        this.menu = Some(Menu::context(event.position, None, items, 0.0));
        this.notify_shell(cx);
    })
}

fn hold(
    cx: &Context<App>,
    item: &Playlist,
) -> impl Fn(Point<Pixels>, &mut Window, &mut gpui::App) + 'static {
    let item = item.clone();
    let entity = cx.entity();
    move |position, _, cx| {
        entity.update(cx, |this, cx| {
            let items = actions::shelf(this, &item, cx);
            this.menu = Some(Menu::context(position, None, items, 0.0));
            this.notify_shell(cx);
        });
    }
}
