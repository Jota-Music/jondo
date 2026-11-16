use std::rc::Rc;

use crate::shared::music::domain::Playlist;
use crate::shell::app::{Jondo, Order, Table};

impl Jondo {
    pub fn album_rows(&mut self, id: &str, cx: &gpui::App) -> Table {
        let key = format!("album|{id}|{}", self.ui.library_revision);
        self.table(key, |app| {
            let tracks = app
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
        let key = format!("artist|{id}|{}", self.ui.library_revision);
        self.table(key, |app| {
            let tracks = app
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
        let key = format!("user|{username}|{}", self.ui.library_revision);
        self.cache(
            |ui| &mut ui.user_playlists,
            key,
            |app| {
                app.catalog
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
            self.ui.channel_query,
            self.ui.channel_order,
            self.catalog
                .read(cx)
                .channels
                .value(id)
                .map_or(0, |channel| channel.videos.len()),
            self.ui.library_revision
        );
        self.table(key, |app| {
            let videos = app
                .catalog
                .read(cx)
                .channels
                .value(id)
                .map(|channel| channel.videos.clone())
                .unwrap_or_default();
            Table::build(videos, &app.ui.channel_query, app.ui.channel_order, true)
        })
    }

    pub fn search_rows(&mut self) -> Table {
        let key = format!(
            "search|{}|{}",
            self.search.query,
            self.search.songs.list().len()
        );
        self.table(key, |app| {
            Table::build(app.search.songs.list().to_vec(), "", Order::Added, false)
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
        self.table(key, |app| {
            let tracks = app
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
