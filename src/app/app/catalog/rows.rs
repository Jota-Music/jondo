use std::rc::Rc;

use crate::app::{Order, Table, views::App};
use crate::music::domain::Playlist;

impl App {
    pub fn album_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let key = format!("album|{id}|{}", self.revision);
        self.table(key, |this| {
            let tracks = this
                .catalog
                .read(cx)
                .albums
                .value(id)
                .map(|album| album.tracks.clone())
                .unwrap_or_default();
            Table::build(tracks, "", Order::Added, false)
        })
    }

    pub fn artist_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let key = format!("artist|{id}|{}", self.revision);
        self.table(key, |this| {
            let tracks = this
                .catalog
                .read(cx)
                .artists
                .value(id)
                .map(|artist| artist.tracks.clone())
                .unwrap_or_default();
            Table::build(tracks, "", Order::Added, false)
        })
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
