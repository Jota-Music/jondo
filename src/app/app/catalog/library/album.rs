use crate::app::{Event, views::App};
use crate::music::domain::Album;
use crate::music::spotify;
use crate::shared::refresh::AFTER;

impl App {
    pub fn ensure_album(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).albums.waiting(id) {
            return;
        }

        let disk = spotify::cached_album(id);
        if !self.catalog.update(cx, |catalog, _| {
            catalog.albums.paint(id.to_owned(), disk, AFTER)
        }) {
            return;
        }

        self.load_album(id, cx);
    }

    /// Fetches an album again over the copy already on screen, so reopening a
    /// disc refreshes it in place instead of blanking the page first.
    pub fn reload_album(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).albums.loading(id) {
            return;
        }

        self.load_album(id, cx);
    }

    fn load_album(&mut self, id: &str, cx: &mut gpui::App) {
        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        if !self
            .catalog
            .update(cx, |catalog, _| catalog.albums.fetch(id))
        {
            return;
        }

        let id = id.to_owned();
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = spotify::album(&http, &session, &id).await;
            Event::SpotifyAlbum(id, result)
        });
    }

    pub fn album(&self, id: &str, cx: &gpui::App) -> Option<Album> {
        self.catalog.read(cx).albums.value(id).cloned()
    }
}
