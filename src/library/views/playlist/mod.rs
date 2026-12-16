use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    ClickEvent, Div, InteractiveElement, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels,
    Point, Stateful, StatefulInteractiveElement, Window,
};

use crate::library::domain::Playlist;
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::components::hold;

pub mod card;
pub mod row;

pub(crate) type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Down = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Moved = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut gpui::App)>;
pub(crate) type Held = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut gpui::App)>;

/// The pointer wiring a playlist card and row share: the app builds it and
/// hands it in, so the layout never knows the app that owns it.
pub(crate) struct Handlers {
    pub play: Click,
    pub save: Click,
    pub remove: Click,
    pub open: Click,
    pub press: Down,
    pub over: Moved,
    pub context: Down,
    pub hold: Held,
}

/// Wires the gestures every playlist surface answers: a drag press, a right
/// press for the menu, a click that opens it and the long press that lifts it.
pub(crate) fn pointer(
    element: Stateful<Div>,
    draggable: bool,
    handlers: &Handlers,
) -> Stateful<Div> {
    let press = handlers.press.clone();
    let over = handlers.over.clone();
    let context = handlers.context.clone();
    let open = handlers.open.clone();
    let hold = handlers.hold.clone();

    element
        .when(draggable, |this| {
            this.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                press(event, window, cx)
            })
            .on_mouse_move(move |event, window, cx| over(event, window, cx))
        })
        .on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
            context(event, window, cx)
        })
        .on_click(move |event, window, cx| open(event, window, cx))
        .child(hold::hold(move |position, window, cx| {
            hold(position, window, cx)
        }))
}

/// Liked Songs arrives from Spotify with no name of its own.
pub(crate) fn title(playlist: &Playlist) -> String {
    if playlist.liked() {
        t("Liked Songs").to_owned()
    } else {
        playlist.name.clone()
    }
}

/// The line under the name in a card and in a row: the playlist's own subtitle,
/// its owner, or the track count when it carries neither. Liked Songs shows no
/// line, because the title already says it.
pub(crate) fn subtitle(playlist: &Playlist) -> String {
    if playlist.liked() {
        return String::new();
    }

    playlist
        .subtitle
        .clone()
        .or_else(|| playlist.owner.clone())
        .filter(|subtitle| !subtitle.is_empty())
        .unwrap_or_else(|| i18n::count(playlist.track_count as usize, "1 song", "{count} songs"))
}
