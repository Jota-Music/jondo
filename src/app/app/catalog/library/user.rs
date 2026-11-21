use crate::app::{Event, views::App};
use crate::music::domain::UserView;
use crate::music::spotify;
use crate::shared::refresh::AFTER;

impl App {
    pub fn ensure_user(&mut self, username: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).users.waiting(username) {
            return;
        }

        let disk = spotify::cached_user(username);
        if !self.catalog.update(cx, |catalog, _| {
            catalog.users.paint(username.to_owned(), disk, AFTER)
        }) {
            return;
        }

        self.load_user(username, cx);
    }

    /// Fetches a profile again over the copy already on screen.
    pub fn reload_user(&mut self, username: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).users.loading(username) {
            return;
        }

        self.load_user(username, cx);
    }

    fn load_user(&mut self, username: &str, cx: &mut gpui::App) {
        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        if !self
            .catalog
            .update(cx, |catalog, _| catalog.users.fetch(username))
        {
            return;
        }

        let username = username.to_owned();
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = spotify::user(&http, &session, &username).await;
            Event::SpotifyUser(username, result)
        });
    }

    pub fn user(&self, username: &str, cx: &gpui::App) -> Option<UserView> {
        self.catalog.read(cx).users.value(username).cloned()
    }
}
