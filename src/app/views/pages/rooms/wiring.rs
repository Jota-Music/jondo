use std::rc::Rc;

use gpui::{ClickEvent, Context, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window};

use crate::app::views::App;
use crate::app::views::menu::{self, Command, Menu};
use crate::music::domain::Room;
use crate::music::views::rooms::{Click, Handlers};

use super::menu::room_menu;

/// Every pointer event a room card answers, bound to the app that owns the
/// shelf. The card itself only lays the room out.
pub(crate) fn handlers(
    cx: &Context<App>,
    room: &Room,
    ephemeral: bool,
    connected: bool,
) -> Handlers {
    Handlers {
        press: Rc::new(press(cx, &room.id)),
        over: Rc::new(over(cx, &room.id)),
        edit: Rc::new(edit(cx, room)),
        context: Rc::new(context(cx, room, ephemeral, connected)),
        hold: Rc::new(hold(cx, room, ephemeral, connected)),
        remove: run(cx, Command::RoomRemove(room.id.clone())),
        save: run(cx, Command::RoomSave),
        join: run(cx, Command::RoomConnect(room.clone())),
        leave: run(cx, Command::RoomLeave),
    }
}

/// The four room actions are commands, so a card button and the context menu
/// land on the same handler.
fn run(cx: &Context<App>, command: Command) -> Click {
    Rc::new(cx.listener(move |this, _: &ClickEvent, window, cx| {
        cx.stop_propagation();
        menu::execute(command.clone(), this, window, cx);
        cx.notify();
    }))
}

fn press(
    cx: &Context<App>,
    id: &str,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let id = id.to_owned();
    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
        this.rooms_ui.pressed = Some(id.clone());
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

        let Some(from) = this.rooms_ui.pressed.clone() else {
            return;
        };

        if from == id && this.rooms_ui.drag_from.is_none() {
            return;
        }

        if this.rooms_ui.drag_from.as_deref() == Some(from.as_str())
            && this.rooms_ui.drag_to.as_deref() == Some(id.as_str())
        {
            return;
        }

        this.rooms_ui.drag_from = Some(from);
        this.rooms_ui.drag_to = Some(id.clone());
        cx.notify();
    })
}

fn edit(
    cx: &Context<App>,
    room: &Room,
) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    let target = room.clone();
    cx.listener(move |this, _: &ClickEvent, window, cx| {
        if this.rooms_ui.drag_from.is_some() {
            // The click stops the mouse up here, so the page never sees it:
            // settle the drag before swallowing the click.
            this.finish_drag(cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }

        this.edit_room(&target, window, cx);
        cx.notify();
    })
}

fn context(
    cx: &Context<App>,
    room: &Room,
    ephemeral: bool,
    connected: bool,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let target = room.clone();
    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
        this.menu = Some(Menu::context(
            event.position,
            None,
            room_menu(&target, ephemeral, connected),
            0.0,
        ));
        this.notify_shell(cx);
    })
}

fn hold(
    cx: &Context<App>,
    room: &Room,
    ephemeral: bool,
    connected: bool,
) -> impl Fn(Point<Pixels>, &mut Window, &mut gpui::App) + 'static {
    let target = room.clone();
    let entity = cx.entity();
    move |position, _, cx| {
        entity.update(cx, |this, cx| {
            this.menu = Some(Menu::context(
                position,
                None,
                room_menu(&target, ephemeral, connected),
                0.0,
            ));
            this.notify_shell(cx);
        });
    }
}
