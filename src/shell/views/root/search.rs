use crate::catalog::domain::id;
use crate::catalog::domain::link::{YoutubeRef, spotify_id, spotify_link, youtube_ref};
use crate::shell::domain::Route;
use gpui::Context;

use super::*;

impl App {
    pub fn catalog_search(&mut self, query: String, cx: &mut Context<Self>) {
        let query = query.trim().to_owned();
        if query.is_empty() {
            return;
        }

        if let Some((kind, id)) = spotify_link(&query) {
            self.ui.search_open = false;
            self.open_spotify(kind, id, cx);
            self.sync_route();
            self.paint_page(cx);
            return;
        }

        if self.pages.search.search_type != SearchType::User && spotify_id(&query) {
            let id = query.clone();
            match self.pages.search.search_type {
                SearchType::Track => self.catalog_track(id, cx),
                SearchType::Album => self.open(Route::Album(id::album(&id)), cx),
                SearchType::Artist => self.open(Route::Artist(id::artist(&id)), cx),
                SearchType::Playlist => self.open(
                    Route::Playlist(id::playlist(&format!("spotify:playlist:{id}"))),
                    cx,
                ),
                SearchType::User => {}
            }

            self.sync_route();
            self.paint_page(cx);
            return;
        }

        if self.pages.search.search_type == SearchType::User {
            self.open(Route::User(id::user(&query)), cx);
            return;
        }

        if self.pages.search.search_type != SearchType::Track {
            self.open(Route::Catalog(self.pages.search.search_type, query), cx);
            return;
        }

        self.catalog_track(query, cx);
        self.sync_route();
        self.paint_page(cx);
    }

    pub fn search(&mut self, query: String, cx: &mut Context<Self>) {
        let query = query.trim().to_owned();
        if query.is_empty() {
            return;
        }

        self.clear_selection();
        let reference = youtube_ref(&query);
        if let Some(YoutubeRef::Channel(id)) = &reference {
            self.ui.search_open = false;
            self.open(Route::Channel(id::channel(id)), cx);
            return;
        }

        if let Some((kind, id)) = spotify_link(&query) {
            self.ui.search_open = false;
            self.open_spotify(kind, id, cx);
            self.sync_route();
            self.paint_page(cx);
            return;
        }

        self.ui.search_open = true;
        self.navigate(Route::Search(query), cx);
        self.sync_route();
        self.paint_page(cx);
    }
}
