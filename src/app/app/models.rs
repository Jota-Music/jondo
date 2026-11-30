use std::rc::Rc;

use crate::music::domain::{Follow, Playlist, Source};

use super::*;

/// The row caches a list page paints from. They hold presentation copies, not
/// state: the pages rebuild them when their key changes, and the open window
/// names the key.
#[derive(Default)]
pub struct Models {
    pub table: Table,
    /// The queue ids the open list paints its order preview with, kept until
    /// the queue itself changes instead of rebuilding them every frame.
    pub queue_visible: Option<(u64, Rc<Vec<String>>)>,
    pub shelf: Cache<Playlist>,
    pub follows: Cache<Follow>,
    pub following_page: Cache<Follow>,
    pub user_playlists: Cache<Playlist>,
}

#[cfg(target_os = "android")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PendingSaf {
    Import,
}

/// The source a search runs on. A stored account makes the chosen switch
/// authoritative even while the session connects, so a search typed during
/// startup is not silently answered by YouTube.
pub(crate) fn chosen_source(account: bool, chosen: Source) -> Source {
    if account { chosen } else { Source::YouTube }
}
