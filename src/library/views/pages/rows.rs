use std::rc::Rc;

use crate::catalog::domain::Song;
use crate::library::domain::{Follow, Playlist};
use crate::shell::views::App;
use crate::shell::{Cache, Filter, Models, Order, Table};

/// The row caches a page paints from live with the paint: the frame that asks
/// for a table or a list fills it, keyed by route, filter and revision, so a
/// use case never mutates what a render reads.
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

    pub fn shelf(&mut self, cx: &mut gpui::App) -> Rc<Vec<Playlist>> {
        let key = format!("shelf|{:?}|{}", self.pages.shelf.filter, self.revision);
        self.cache(
            |models| &mut models.shelf,
            key,
            |this| this.home_playlists(cx),
        )
    }

    pub fn follows(&mut self, cx: &mut gpui::App) -> Rc<Vec<Follow>> {
        let key = format!("follows|{}", self.revision);
        self.cache(
            |models| &mut models.follows,
            key,
            |this| this.following_all(cx),
        )
    }

    pub fn following_page(&mut self, cx: &mut gpui::App) -> Rc<Vec<Follow>> {
        let key = format!(
            "following|{:?}|{}",
            self.pages.following.filter, self.revision
        );
        self.cache(
            |models| &mut models.following_page,
            key,
            |this| {
                this.follows(cx)
                    .iter()
                    .filter(|follow| match this.pages.following.filter {
                        Filter::All => true,
                        Filter::YouTube => {
                            follow.kind == crate::library::domain::FollowKind::Channel
                        }
                        Filter::Spotify => {
                            follow.kind != crate::library::domain::FollowKind::Channel
                        }
                        Filter::Local => false,
                    })
                    .cloned()
                    .collect()
            },
        )
    }

    pub fn rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let key = format!(
            "playlist|{id}|{}|{:?}|{}|{}",
            self.pages.playlist.query,
            self.pages.playlist.order,
            self.song_count(id, cx),
            self.revision
        );
        self.table(key, |this| this.playlist_table(id, cx))
    }

    pub fn album_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let tracks = self
            .catalog
            .read(cx)
            .albums
            .value(id)
            .map(|album| album.tracks.clone())
            .unwrap_or_default();
        self.tracks(format!("album|{id}|{}", self.revision), tracks)
    }

    pub fn artist_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let tracks = self
            .catalog
            .read(cx)
            .artists
            .value(id)
            .map(|artist| artist.tracks.clone())
            .unwrap_or_default();
        self.tracks(format!("artist|{id}|{}", self.revision), tracks)
    }

    /// The table a disc or an artist page shows: its tracklist in the order the
    /// source sent it, with no filter of its own.
    fn tracks(&mut self, key: String, tracks: Vec<Song>) -> Table {
        self.table(key, move |_| Table::build(tracks, "", Order::Added, false))
    }

    pub fn user_playlists(&mut self, username: &str, cx: &gpui::App) -> Rc<Vec<Playlist>> {
        let key = format!("user|{username}|{}", self.revision);
        self.cache(
            |models| &mut models.user_playlists,
            key,
            |this| {
                this.catalog
                    .read(cx)
                    .users
                    .value(username)
                    .map(|user| user.playlists.clone())
                    .unwrap_or_default()
            },
        )
    }

    pub fn channel_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let key = format!(
            "channel|{id}|{}|{:?}|{}|{}",
            self.pages.channel.query,
            self.pages.channel.order,
            self.catalog
                .read(cx)
                .channels
                .value(id)
                .map_or(0, |channel| channel.videos.len()),
            self.revision
        );
        self.table(key, |this| {
            let videos = this
                .catalog
                .read(cx)
                .channels
                .value(id)
                .map(|channel| channel.videos.clone())
                .unwrap_or_default();
            Table::build(
                videos,
                &this.pages.channel.query,
                this.pages.channel.order,
                true,
            )
        })
    }

    pub fn search_rows(&mut self) -> Table {
        let key = format!(
            "search|{}|{}",
            self.pages.search.state.query,
            self.pages.search.state.songs.list().len()
        );
        self.table(key, |this| {
            Table::build(
                this.pages.search.state.songs.list().to_vec(),
                "",
                Order::Added,
                false,
            )
        })
    }

    pub fn catalog_rows(&mut self, cx: &gpui::App) -> Table {
        let key = {
            let catalog = self.catalog.read(cx);
            let count = catalog
                .search
                .value
                .as_ref()
                .map_or(0, |search| search.tracks.len());
            format!("catalog|{}|{count}", catalog.query)
        };
        self.table(key, |this| {
            let tracks = this
                .catalog
                .read(cx)
                .search
                .value
                .as_ref()
                .map(|search| search.tracks.clone())
                .unwrap_or_default();
            Table::build(tracks, "", Order::Added, false)
        })
    }
}
