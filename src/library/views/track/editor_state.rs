use std::time::Instant;

use crate::catalog::domain::Song;
use crate::catalog::views::adapters::youtube::Video;
use crate::library::domain::Mode;
use crate::shared::kernel::app::Load;

#[derive(Default)]
pub struct Editor {
    pub song: Option<Song>,
    pub mode: Mode,
    pub link: String,
    pub load: bool,
    pub search: String,
    pub query: String,
    pub results: Load<Vec<Video>>,
    pub resolving: bool,
    pub(crate) link_at: Option<Instant>,
    pub(crate) search_at: Option<Instant>,
}

impl Editor {
    /// Whether a debounced link or search resolve is still owed a frame.
    pub fn waiting(&self) -> bool {
        self.link_at.is_some() || self.search_at.is_some()
    }
}
