use crate::catalog::domain::Album;
use crate::catalog::views::adapters::spotify;
use crate::shell::{Event, views::App};

impl App {
    pub fn ensure_album(&mut self, id: &str, cx: &mut gpui::App) {
        self.ensure_entity(
            id,
            |catalog| &catalog.albums,
            |catalog| &mut catalog.albums,
            spotify::cached_album(id),
            Self::load_album,
            cx,
        );
    }

    /// Fetches an album again over the copy already on screen, so reopening a
    /// disc refreshes it in place instead of blanking the page first.
    pub fn reload_album(&mut self, id: &str, cx: &mut gpui::App) {
        self.reload_entity(id, |catalog| &catalog.albums, Self::load_album, cx);
    }

    fn load_album(&mut self, id: &str, cx: &mut gpui::App) {
        self.load_spotify(
            id,
            |catalog, id| catalog.albums.fetch(id),
            |http, session, id| async move { spotify::album(&http, &session, &id).await },
            Event::SpotifyAlbum,
            cx,
        );
    }

    pub fn album(&self, id: &str, cx: &gpui::App) -> Option<Album> {
        self.entity(id, |catalog| &catalog.albums, cx)
    }
}
