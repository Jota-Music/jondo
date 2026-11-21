use crate::app::{Event, views::App};
use crate::music::domain::{Album, ArtistView};
use crate::music::spotify;
use crate::shared::refresh::AFTER;

impl App {
    pub fn ensure_discography(&mut self, artist_id: &str, group: &str, cx: &mut gpui::App) {
        let key = (artist_id.to_owned(), group.to_owned());
        {
            let catalog = self.catalog.read(cx);
            if catalog.discography.contains(&key) || catalog.discography_loading.contains(&key) {
                return;
            }
        }

        let albums: Vec<Album> = {
            let catalog = self.catalog.read(cx);
            let Some(artist) = catalog.artists.value(artist_id) else {
                return;
            };

            artist
                .albums
                .iter()
                .filter(|album| album.group == group)
                .cloned()
                .collect()
        };

        if albums.is_empty() {
            self.catalog
                .update(cx, |catalog, _| catalog.discography.insert(key));
            return;
        }

        if albums
            .iter()
            .all(|album| album.cover.is_some() && !album.name.is_empty())
        {
            self.catalog
                .update(cx, |catalog, _| catalog.discography.insert(key));
            return;
        }

        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        let http = self.http.clone();
        let artist_id = artist_id.to_owned();
        let group = group.to_owned();
        self.catalog
            .update(cx, |catalog, _| catalog.discography_loading.insert(key));
        self.jobs.spawn(async move {
            let mut albums = albums;
            spotify::enrich_albums(&http, &session, &mut albums).await;
            Event::SpotifyDiscography(artist_id, group, Ok(albums))
        });
    }

    pub fn discography_ready(&self, artist_id: &str, group: &str, cx: &gpui::App) -> bool {
        self.catalog
            .read(cx)
            .discography
            .contains(&(artist_id.to_owned(), group.to_owned()))
    }

    pub fn ensure_artist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).artists.waiting(id) {
            return;
        }

        let disk = spotify::cached_artist(id);
        if !self.catalog.update(cx, |catalog, _| {
            catalog.artists.paint(id.to_owned(), disk, AFTER)
        }) {
            return;
        }

        self.load_artist(id, cx);
    }

    /// Fetches an artist again over the copy already on screen.
    pub fn reload_artist(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).artists.loading(id) {
            return;
        }

        self.load_artist(id, cx);
    }

    fn load_artist(&mut self, id: &str, cx: &mut gpui::App) {
        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        if !self
            .catalog
            .update(cx, |catalog, _| catalog.artists.fetch(id))
        {
            return;
        }

        let id = id.to_owned();
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = spotify::artist(&http, &session, &id).await;
            Event::SpotifyArtist(id, result)
        });
    }

    /// Loads the missing album covers for every group the artist page shows.
    /// Called when the artist arrives, not while the page renders.
    pub fn ensure_artist_meta(&mut self, id: &str, cx: &mut gpui::App) {
        let groups = {
            let catalog = self.catalog.read(cx);
            let Some(artist) = catalog.artists.value(id) else {
                return;
            };

            crate::music::domain::groups(&artist.albums)
        };

        for group in groups {
            self.ensure_discography(id, &group, cx);
        }
    }

    pub fn artist(&self, id: &str, cx: &gpui::App) -> Option<ArtistView> {
        self.catalog.read(cx).artists.value(id).cloned()
    }
}
