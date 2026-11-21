use std::rc::Rc;

use gpui::{ClickEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window};

use crate::music::domain::Playlist;
use crate::shared::i18n::{self, t};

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
