pub(crate) mod ranking;

use std::collections::{HashSet, VecDeque};

use crate::catalog::domain::{Album, ArtistView, Source, SpotifySearch};
use crate::library::domain::{ChannelView, Playlist, UserView};
use crate::shared::kernel::app::{Load, Pending};

/// What discovery keeps: the search, the entities a page opens by id, and the
/// playlist cache the player and the lists read.
#[derive(Default)]
pub struct Catalog {
    pub query: String,
    pub search: Load<SpotifySearch>,
    /// The query whose search already failed, so a page does not retry it on
    /// every frame.
    pub failed: Option<String>,
    /// A query typed before the Spotify session finished connecting.
    pub pending: Option<String>,
    pub playlists: Pending<String, Playlist>,
    pub albums: Pending<String, Album>,
    pub artists: Pending<String, ArtistView>,
    pub users: Pending<String, UserView>,
    pub channels: Pending<String, ChannelView>,
    pub discography: HashSet<(String, String)>,
    pub discography_loading: HashSet<(String, String)>,
    pub recent: VecDeque<String>,
}

impl Catalog {
    pub(crate) fn needs_search(&self, query: &str) -> bool {
        self.failed.as_deref() != Some(query)
            && (self.query != query || (self.search.value.is_none() && !self.search.loading))
    }

    pub fn begin(&mut self, query: &str) {
        self.query = query.to_owned();
        self.search = Load::default();
        self.search.begin();
    }
}

/// The source a search runs on. A stored account makes the chosen switch
/// authoritative even while the session connects, so a search typed during
/// startup is not silently answered by YouTube.
pub(crate) fn chosen_source(account: bool, chosen: Source) -> Source {
    if account { chosen } else { Source::YouTube }
}
