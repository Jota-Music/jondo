use std::rc::Rc;

use crate::shared::music::domain::{Order, Song, visible};

/// The rows a list page shows: indices into the song set, the songs those
/// indices point at, and the ids of the visible ones. A page keeps the table
/// while its key holds, so a frame never copies the list it paints.
#[derive(Default, Clone)]
pub struct Table {
    pub(crate) key: Option<String>,
    pub rows: Rc<Vec<usize>>,
    pub full: Rc<Vec<Song>>,
    pub ids: Rc<Vec<String>>,
    /// The visible songs themselves, in the order the page lists them: this is
    /// the list a play from this table queues, order and filter included.
    pub songs: Rc<Vec<Song>>,
}

impl Table {
    pub fn build(songs: Vec<Song>, query: &str, order: Order, searchable: bool) -> Self {
        let full = Rc::new(songs);
        let rows = visible(&full, query, order, searchable);
        let ids = rows
            .iter()
            .filter_map(|index| full.get(*index).map(|song| song.id.clone()))
            .collect();
        // Only an unfiltered list can share the full one: a filter that keeps
        // the first rows leaves indices that look like the start of it.
        let songs = if rows.len() == full.len() && rows.iter().copied().eq(0..full.len()) {
            full.clone()
        } else {
            Rc::new(
                rows.iter()
                    .filter_map(|index| full.get(*index).cloned())
                    .collect(),
            )
        };

        Self {
            key: None,
            rows: Rc::new(rows),
            full,
            ids: Rc::new(ids),
            songs,
        }
    }
}

/// A list a page derives from the library, held while its key does. Sharing the
/// `Rc` keeps a frame from rebuilding the list it paints.
pub struct Cache<T> {
    pub(crate) key: Option<String>,
    pub value: Rc<Vec<T>>,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self {
            key: None,
            value: Rc::new(Vec::new()),
        }
    }
}

impl<T> Clone for Cache<T> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            value: self.value.clone(),
        }
    }
}

#[cfg(test)]
#[path = "table.test.rs"]
mod tests;
