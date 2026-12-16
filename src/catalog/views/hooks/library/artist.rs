use crate::catalog::domain::{Album, ArtistView};
use crate::catalog::views::adapters::spotify;
use crate::shell::{Event, views::App};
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
        self.ensure_entity(
            id,
            |catalog| &catalog.artists,
            |catalog| &mut catalog.artists,
            spotify::cached_artist(id),
            Self::load_artist,
            cx,
        );
    }

    /// Fetches an artist again over the copy already on screen.
    pub fn reload_artist(&mut self, id: &str, cx: &mut gpui::App) {
        self.reload_entity(id, |catalog| &catalog.artists, Self::load_artist, cx);
    }

    fn load_artist(&mut self, id: &str, cx: &mut gpui::App) {
        self.load_spotify(
            id,
            |catalog, id| catalog.artists.fetch(id),
            |http, session, id| async move { spotify::artist(&http, &session, &id).await },
            Event::SpotifyArtist,
            cx,
        );
    }

    /// Loads the missing album covers for every group the artist page shows.
    /// Called when the artist arrives, not while the page renders.
    pub fn ensure_artist_meta(&mut self, id: &str, cx: &mut gpui::App) {
        let groups = {
            let catalog = self.catalog.read(cx);
            let Some(artist) = catalog.artists.value(id) else {
                return;
            };

            crate::catalog::domain::groups(&artist.albums)
        };

        for group in groups {
            self.ensure_discography(id, &group, cx);
        }
    }

    pub fn artist(&self, id: &str, cx: &gpui::App) -> Option<ArtistView> {
        self.entity(id, |catalog| &catalog.artists, cx)
    }
}
