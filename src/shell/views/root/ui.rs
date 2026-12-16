use std::collections::HashSet;
use std::time::Instant;

use crate::catalog::domain::Song;

use super::*;

/// What the window currently shows: what is open, what is being dragged, what
/// is closing. None of it survives a reload.
pub struct UiState {
    pub search_open: bool,
    pub search_closing: Option<Instant>,
    /// A query to put back in the header field, which needs a window. Set when
    /// history restores a search, so the box shows the page it opened.
    pub search_box: Option<String>,
    pub create_open: bool,
    pub create_name: String,
    pub rename: Option<(String, String)>,
    pub confirm: Option<String>,
    pub removing: Option<(String, Vec<String>)>,
    pub picker: Option<Vec<Song>>,
    pub picker_targets: HashSet<String>,
    pub choice: Option<Choice>,
    pub queue_open: bool,
    pub queue_closing: Option<Instant>,
    pub grid: bool,
    /// Set when entering a channel: the filter is already clear, and the field
    /// that shows it has to clear too, which needs a window.
    pub channel_reset: bool,
    pub channel_tab: String,
    pub channel_grid: bool,
    /// The lists that already opened once, so only the first visit centers on
    /// the playing track instead of stealing a scroll the user left elsewhere.
    pub opened: HashSet<String>,
    pub dialog_at: Option<Instant>,
    pub player_open: bool,
    pub player_closing: Option<Instant>,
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
    /// The compact bar's volume tip. The icon and its panel report hover
    /// apart, so a pointer crossing from one into the other never closes it.
    pub volume_icon: bool,
    pub volume_tip: bool,
    pub following_grid: bool,
    pub user_grid: bool,
    pub artist_tab: String,
    pub artist_grid: bool,
    pub artist_open: String,
    pub cookies_draft: String,
    pub cookies_open: bool,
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
            search_box: None,
            create_open: false,
            create_name: String::new(),
            rename: None,
            confirm: None,
            removing: None,
            picker: None,
            picker_targets: HashSet::new(),
            choice: None,
            queue_open: false,
            queue_closing: None,
            grid: true,
            channel_reset: false,
            channel_tab: "videos".to_owned(),
            channel_grid: true,
            opened: HashSet::new(),
            dialog_at: None,
            player_open: false,
            player_closing: None,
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
            volume_icon: false,
            volume_tip: false,
            following_grid: true,
            user_grid: true,
            artist_tab: "tracks".to_owned(),
            artist_grid: true,
            artist_open: String::new(),
            cookies_draft: String::new(),
            cookies_open: false,
            update_dismissed: false,
            backup_sheet: false,
            backup_closing: None,
        }
    }
}
