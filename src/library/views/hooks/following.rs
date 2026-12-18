use std::sync::Arc;

use crate::catalog::views::adapters::spotify;
use crate::library::app::follow;
use crate::library::domain::{Follow, FollowKind};
use crate::shell::{Event, Route, views::App};

impl App {
    pub fn toggle_follow(&mut self, follow: &Follow, cx: &mut gpui::App) {
        let store = &mut self.store;
        if !follow::toggle(
            &mut store.follows,
            &mut store.follows_at,
            &mut store.follow_graves,
            follow,
        ) {
            return;
        }

        self.library_changed(cx);
    }

    pub fn following(&self) -> &[Follow] {
        &self.store.follows
    }

    pub fn following_all(&self, cx: &gpui::App) -> Vec<Follow> {
        let library = self.library.read(cx);
        let catalog = self.catalog.read(cx);
        follow::merge(
            &self.store.follows,
            &library.follows,
            &library.friends,
            |id| catalog.artists.value(id),
            |id| catalog.channels.value(id),
            |id| catalog.users.value(id),
        )
    }

    pub fn follow_route(&self, follow: &Follow) -> Route {
        match follow.kind {
            FollowKind::Artist => Route::Artist(follow.id.clone()),
            FollowKind::Channel => Route::Channel(follow.id.clone()),
            FollowKind::User => Route::User(follow.id.clone()),
        }
    }

    pub fn ensure_follow_meta(&mut self, cx: &mut gpui::App) {
        for follow in self.following_all(cx).iter() {
            let target = follow.target().to_owned();
            if target.is_empty() {
                continue;
            }

            let known = !follow.name.is_empty() && follow.name != target;
            if known && follow.image.is_some() {
                continue;
            }

            match follow.kind {
                FollowKind::Artist => self.ensure_artist(&follow.id, cx),
                FollowKind::Channel => self.ensure_channel(&follow.id, cx),
                FollowKind::User => self.ensure_user(&follow.id, cx),
            }
        }
    }

    pub fn load_following(&mut self, session: Arc<spotify::Session>, cx: &mut gpui::App) {
        if self.library.read(cx).following.loading || self.settings.read(cx).user.is_empty() {
            return;
        }

        self.library
            .update(cx, |library, _| library.following.loading = true);
        let http = self.http.clone();
        let username = self.settings.read(cx).user.clone();
        let following_session = session.clone();
        self.jobs.spawn(async move {
            Event::SpotifyFollowing(spotify::following(&http, &following_session, &username).await)
        });
        let http = self.http.clone();
        self.jobs
            .spawn(async move { Event::SpotifyFriends(spotify::friends(&http, &session).await) });
    }

    pub fn ensure_following(&mut self, cx: &mut gpui::App) {
        let library = self.library.read(cx);
        if library.following.value.is_some() || library.following.loading {
            return;
        }

        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        self.load_following(session, cx);
    }
}
