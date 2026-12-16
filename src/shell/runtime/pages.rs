use crate::catalog::domain::{Filter, Order, SearchType, Source};
use crate::shell::domain::ui::SearchState;

/// The state each route keeps while the window stands on it: the text typed on
/// a list, the order picked for it and the search slots. It is not part of any
/// feature — the catalog does not know what a page is — and it is not part of
/// the store either, except for the filters a launch restores.
#[derive(Default)]
pub struct Pages {
    pub(crate) search: SearchPage,
    pub(crate) shelf: ShelfPage,
    pub(crate) following: FollowingPage,
    pub(crate) playlist: PlaylistPage,
    pub(crate) channel: ChannelPage,
}

#[derive(Default)]
pub struct SearchPage {
    pub(crate) query: String,
    pub(crate) search_type: SearchType,
    pub(crate) source: Source,
    pub(crate) state: SearchState,
}

#[derive(Default)]
pub struct ShelfPage {
    pub(crate) filter: Filter,
}

#[derive(Default)]
pub struct FollowingPage {
    pub(crate) filter: Filter,
}

#[derive(Default)]
pub struct PlaylistPage {
    pub(crate) query: String,
    pub(crate) order: Order,
}

#[derive(Default)]
pub struct ChannelPage {
    pub(crate) query: String,
    pub(crate) order: Order,
}
