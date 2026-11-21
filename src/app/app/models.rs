use crate::app::views::App;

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

impl App {
    /// The table a list page paints, rebuilt only when its key changes. The
    /// page names the key (route, filter, revision) and builds the rows; a
    /// frame that matches the key reuses the copy already in memory.
    pub(crate) fn table(&mut self, key: String, build: impl FnOnce(&Self) -> Table) -> Table {
        if self.models.table.key.as_deref() != Some(key.as_str()) {
            self.models.table = Table {
                key: Some(key),
                ..build(self)
            };
        }

        self.models.table.clone()
    }

    /// The list a page derives from the library, rebuilt only when its key
    /// changes. `slot` names the cache the page paints; `build` fills it.
    pub(crate) fn cache<T>(
        &mut self,
        slot: impl Fn(&mut Models) -> &mut Cache<T>,
        key: String,
        build: impl FnOnce(&mut Self) -> Vec<T>,
    ) -> Rc<Vec<T>> {
        if slot(&mut self.models).key.as_deref() != Some(key.as_str()) {
            let value = Rc::new(build(self));
            *slot(&mut self.models) = Cache {
                key: Some(key),
                value,
            };
        }

        slot(&mut self.models).value.clone()
    }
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
