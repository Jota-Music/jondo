use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use crate::shared::music::domain::{Follow, Playlist, Song, Source};

use super::*;

impl Jondo {
    /// The table a list page paints, rebuilt only when its key changes. The
    /// page names the key (route, filter, revision) and builds the rows; a
    /// frame that matches the key reuses the copy already in memory.
    pub(crate) fn table(&mut self, key: String, build: impl FnOnce(&Self) -> Table) -> Table {
        if self.ui.table.key.as_deref() != Some(key.as_str()) {
            self.ui.table = Table {
                key: Some(key),
                ..build(self)
            };
        }

        self.ui.table.clone()
    }

    /// The list a page derives from the library, rebuilt only when its key
    /// changes. `slot` names the cache the page paints; `build` fills it.
    pub(crate) fn cache<T>(
        &mut self,
        slot: impl Fn(&mut UiState) -> &mut Cache<T>,
        key: String,
        build: impl FnOnce(&mut Self) -> Vec<T>,
    ) -> Rc<Vec<T>> {
        if slot(&mut self.ui).key.as_deref() != Some(key.as_str()) {
            let value = Rc::new(build(self));
            *slot(&mut self.ui) = Cache {
                key: Some(key),
                value,
            };
        }

        slot(&mut self.ui).value.clone()
    }
}

pub struct UiState {
    pub search_open: bool,
    pub search_closing: Option<Instant>,
    pub query: String,
    /// A query to put back in the header field, which needs a window. Set when
    /// history restores a search, so the box shows the page it opened.
    pub search_box: Option<String>,
    pub search_source: Source,
    pub search_type: SearchType,
    pub create_open: bool,
    pub create_name: String,
    pub rename: Option<(String, String)>,
    pub confirm: Option<String>,
    pub removing: Option<(String, Vec<String>)>,
    pub picker: Option<Vec<Song>>,
    pub picker_targets: HashSet<String>,
    pub choice: Option<Choice>,
    pub queue_open: bool,
    pub compact: bool,
    pub grid: bool,
    pub filter: Filter,
    pub playlist_query: String,
    pub channel_query: String,
    /// Set when entering a channel: the filter is already clear, and the field
    /// that shows it has to clear too, which needs a window.
    pub channel_reset: bool,
    pub channel_tab: String,
    pub channel_grid: bool,
    pub channel_order: Order,
    pub playlist_order: Order,
    /// The lists that already opened once, so only the first visit centers on
    /// the playing track instead of stealing a scroll the user left elsewhere.
    pub opened: HashSet<String>,
    pub table: Table,
    /// The queue ids the open list paints its order preview with, kept until
    /// the queue itself changes instead of rebuilding them every frame.
    pub queue_visible: Option<(u64, Rc<Vec<String>>)>,
    pub shelf: Cache<Playlist>,
    pub follows: Cache<Follow>,
    pub following_page: Cache<Follow>,
    pub user_playlists: Cache<Playlist>,
    pub library_revision: u64,
    pub dialog_at: Option<Instant>,
    pub player_open: bool,
    pub player_closing: Option<Instant>,
    pub queue_closing: Option<Instant>,
    pub closing: Option<Instant>,
    pub drag_playlist: Option<String>,
    pub drag_from: Option<usize>,
    pub drag_to: Option<usize>,
    pub drag_queue_from: Option<usize>,
    pub drag_queue_to: Option<usize>,
    pub drag_shelf_from: Option<String>,
    pub drag_shelf_to: Option<String>,
    pub drag: Option<Drag>,
    pub reorder: Option<Reorder>,
    pub drag_pointer: Option<gpui::Point<gpui::Pixels>>,
    pub drag_scroll: bool,
    pub pressed_shelf: Option<String>,
    pub pressed_song: Option<(usize, gpui::Point<gpui::Pixels>)>,
    pub pressed_queue: Option<(usize, gpui::Point<gpui::Pixels>)>,
    pub sort_mode: bool,
    /// The compact bar's volume tip. The icon and its panel report hover
    /// apart, so a pointer crossing from one into the other never closes it.
    pub volume_icon: bool,
    pub volume_tip: bool,
    pub following_filter: Filter,
    pub following_grid: bool,
    pub user_grid: bool,
    pub artist_tab: String,
    pub artist_grid: bool,
    pub artist_open: String,
    pub cookies_draft: String,
    pub cookies_open: bool,
    pub cookies_error: Option<String>,
    pub cookies_importing: bool,
    pub browser_pick: String,
    pub updating: bool,
    pub update_dismissed: bool,
    /// The phone's three backup sources, and the moment the sheet started
    /// closing so it can animate out like every other sheet.
    pub backup_sheet: bool,
    pub backup_closing: Option<Instant>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            search_open: false,
            search_closing: None,
            query: String::new(),
            search_box: None,
            search_source: Source::YouTube,
            search_type: SearchType::Track,
            create_open: false,
            create_name: String::new(),
            rename: None,
            confirm: None,
            removing: None,
            picker: None,
            picker_targets: HashSet::new(),
            choice: None,
            queue_open: false,
            compact: false,
            grid: true,
            filter: Filter::All,
            playlist_query: String::new(),
            channel_query: String::new(),
            channel_reset: false,
            channel_tab: "videos".to_owned(),
            channel_grid: true,
            channel_order: Order::Added,
            playlist_order: Order::Added,
            opened: HashSet::new(),
            table: Table::default(),
            queue_visible: None,
            shelf: Cache::default(),
            follows: Cache::default(),
            following_page: Cache::default(),
            user_playlists: Cache::default(),
            library_revision: 0,
            dialog_at: None,
            player_open: false,
            player_closing: None,
            queue_closing: None,
            closing: None,
            drag_playlist: None,
            drag_from: None,
            drag_to: None,
            drag_queue_from: None,
            drag_queue_to: None,
            drag_shelf_from: None,
            drag_shelf_to: None,
            drag: None,
            reorder: None,
            drag_pointer: None,
            drag_scroll: false,
            pressed_shelf: None,
            pressed_song: None,
            pressed_queue: None,
            sort_mode: false,
            volume_icon: false,
            volume_tip: false,
            following_filter: Filter::All,
            following_grid: true,
            user_grid: true,
            artist_tab: "tracks".to_owned(),
            artist_grid: true,
            artist_open: String::new(),
            cookies_draft: String::new(),
            cookies_open: false,
            cookies_error: None,
            cookies_importing: false,
            browser_pick: String::new(),
            updating: false,
            update_dismissed: false,
            backup_sheet: false,
            backup_closing: None,
        }
    }
}

#[cfg(target_os = "android")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PendingSaf {
    Import,
}
