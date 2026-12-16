use crate::catalog::views::adapters::spotify;
use crate::library::domain::UserView;
use crate::shell::{Event, views::App};
impl App {
    pub fn ensure_user(&mut self, username: &str, cx: &mut gpui::App) {
        self.ensure_entity(
            username,
            |catalog| &catalog.users,
            |catalog| &mut catalog.users,
            spotify::cached_user(username),
            Self::load_user,
            cx,
        );
    }

    /// Fetches a profile again over the copy already on screen.
    pub fn reload_user(&mut self, username: &str, cx: &mut gpui::App) {
        self.reload_entity(username, |catalog| &catalog.users, Self::load_user, cx);
    }

    fn load_user(&mut self, username: &str, cx: &mut gpui::App) {
        self.load_spotify(
            username,
            |catalog, username| catalog.users.fetch(username),
            |http, session, username| async move { spotify::user(&http, &session, &username).await },
            Event::SpotifyUser,
            cx,
        );
    }

    pub fn user(&self, username: &str, cx: &gpui::App) -> Option<UserView> {
        self.entity(username, |catalog| &catalog.users, cx)
    }
}
