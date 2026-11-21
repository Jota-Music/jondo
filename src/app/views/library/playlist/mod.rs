use std::rc::Rc;

use gpui::{ClickEvent, Context, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window};

use crate::app::views::App;
use crate::app::views::menu::Menu;
use crate::app::views::track::actions;
use crate::music::domain::Playlist;
use crate::music::views::playlist;

pub(crate) mod card;
pub(crate) mod results;
pub(crate) mod row;

pub(crate) use results::results;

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
        press: Rc::new(press(cx, &item.id)),
        over: Rc::new(over(cx, &item.id)),
        context: Rc::new(context(cx, item)),
        hold: Rc::new(hold(cx, item)),
    }
}

/// The shelf item gesture: a press arms the drag, a move reports the target,
/// and a click opens the playlist unless the drag already ate the mouse up.
fn press(
    cx: &Context<App>,
    id: &str,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let id = id.to_owned();
    cx.listener(move |this, _, _, cx| {
        this.ui.pressed_shelf = Some(id.clone());
        cx.notify();
    })
}

fn over(
    cx: &Context<App>,
    id: &str,
) -> impl Fn(&MouseMoveEvent, &mut Window, &mut gpui::App) + 'static {
    let id = id.to_owned();
    cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            return;
        }

        let Some(from) = this.ui.pressed_shelf.clone() else {
            return;
        };

        if from == id && this.ui.drag_shelf_from.is_none() {
            return;
        }

        if this.ui.drag_shelf_from.as_deref() == Some(from.as_str())
            && this.ui.drag_shelf_to.as_deref() == Some(id.as_str())
        {
            return;
        }

        this.ui.drag_shelf_from = Some(from);
        this.ui.drag_shelf_to = Some(id.clone());
        cx.notify();
    })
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

        this.open(crate::app::Route::Playlist(id.clone()), cx);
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
