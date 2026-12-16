use std::sync::Arc;
use std::time::Instant;

use crate::catalog::domain::Source;
use crate::catalog::views::adapters::spotify;
use crate::settings::views::state::{SPOTIFY_RETRY, SPOTIFY_RETRY_MAX};
use crate::shared::i18n::t;
use crate::shell::{Event, Route, SearchType, SpotifyState, cache, views::App};

impl App {
    pub(crate) fn resume_spotify(&mut self, cx: &mut gpui::App) {
        let Some(auth) = self.store.spotify.clone() else {
            return;
        };

        self.settings.update(cx, |settings, _| {
            settings.spotify = SpotifyState::Connecting
        });
        self.settings
            .update(cx, |settings, _| settings.user = auth.username.clone());

        if !auth.signed_in() {
            self.settings
                .update(cx, |settings, _| settings.spotify = SpotifyState::Failed);
            self.settings.update(cx, |settings, _| {
                settings.error = Some(t("Sign in to Spotify again").to_owned())
            });
            return;
        }

        let device = self.store.spotify_device.clone();
        self.jobs.spawn(async move {
            match spotify::Session::connect(&device, &auth).await {
                Ok(session) => Event::SpotifyResumed(session),
                Err(error) => Event::SpotifyFailed(error),
            }
        });
    }

    pub(crate) fn arm_spotify(&mut self, cx: &mut gpui::App) {
        let backoff = self.settings.read(cx).backoff;
        self.settings.update(cx, |settings, _| {
            settings.retry = Some(Instant::now() + backoff);
            settings.backoff = (backoff * 4).min(SPOTIFY_RETRY_MAX);
        });
    }

    pub(crate) fn tick_spotify(&mut self, cx: &mut gpui::App) -> bool {
        let Some(at) = self.settings.read(cx).retry else {
            return false;
        };

        let now = Instant::now();
        if now < at {
            return false;
        }

        self.settings
            .update(cx, |settings, _| settings.retry = None);
        if self.settings.read(cx).spotify == SpotifyState::Failed && self.store.spotify.is_some() {
            self.resume_spotify(cx);
            return true;
        }

        false
    }

    pub fn login_spotify(&mut self, cx: &mut gpui::App) {
        if self.settings.read(cx).spotify == SpotifyState::Connecting {
            return;
        }

        self.settings.update(cx, |settings, _| {
            settings.spotify = SpotifyState::Connecting
        });
        self.notify(t("Complete the sign-in in your browser"));
        let device = self.store.spotify_device.clone();
        self.jobs
            .spawn(async move { Event::SpotifyLogin(spotify::login(device).await) });
    }

    pub fn disconnect_spotify(&mut self, cx: &mut gpui::App) {
        let user = self.settings.read(cx).user.clone();
        self.settings
            .update(cx, |settings, _| settings.spotify = SpotifyState::Off);
        self.settings
            .update(cx, |settings, _| settings.user.clear());
        self.settings
            .update(cx, |settings, _| settings.error = None);
        self.library.update(cx, |library, _| {
            library.spotify.clear();
            library.follows.clear();
            library.friends.clear();
            library.following = Default::default();
        });
        cache::forget_library(&user);
        // The loaded pages belong to the account that just signed out: keeping
        // them would hold its playlists, albums and artists for the session.
        self.catalog.update(cx, |catalog, _| {
            catalog.users.clear();
            catalog.failed = None;
            catalog.discography.clear();
            catalog.discography_loading.clear();
            catalog.playlists.clear();
            catalog.recent.clear();
            catalog.albums.clear();
            catalog.artists.clear();
            catalog.channels.clear();
            catalog.search.loading = false;
            catalog.search.error = None;
            catalog.pending = None;
        });
        self.library.update(cx, |library, _| {
            library.load.error = None;
            library.load.loading = false;
        });
        self.store.spotify = None;
        self.settings.update(cx, |settings, _| settings.auth = None);
        self.settings
            .update(cx, |settings, _| settings.retry = None);
        self.settings
            .update(cx, |settings, _| settings.backoff = SPOTIFY_RETRY);
        if self.pages.search.source == Source::Spotify {
            self.pages.search.source = Source::YouTube;
        }

        self.persist(cx);
    }

    pub(super) fn load_library(&mut self, session: Arc<spotify::Session>, _cx: &mut gpui::App) {
        let http = self.http.clone();
        self.jobs
            .spawn(async move { Event::SpotifyLibrary(spotify::library(&http, &session).await) });
    }

    pub(crate) fn adopt_spotify(&mut self, session: Arc<spotify::Session>, cx: &mut gpui::App) {
        self.settings
            .update(cx, |settings, _| settings.user = session.username());
        let applied = self
            .store
            .spotify
            .as_ref()
            .map(|auth| auth.data.clone())
            .unwrap_or_default();
        self.settings
            .update(cx, |settings, _| settings.applied = applied);
        self.settings
            .update(cx, |settings, _| settings.auth = Some(session.clone()));
        self.settings
            .update(cx, |settings, _| settings.spotify = SpotifyState::On);
        self.settings
            .update(cx, |settings, _| settings.error = None);
        self.settings
            .update(cx, |settings, _| settings.retry = None);
        self.settings
            .update(cx, |settings, _| settings.backoff = SPOTIFY_RETRY);
        self.library
            .update(cx, |library, _| library.load.loading = true);
        self.persist(cx);
        self.load_library(session.clone(), cx);
        self.load_following(session, cx);
        // The route may have been opened before the session existed, which
        // leaves it with nothing in flight: ask again now that it can answer.
        self.ensure_route(cx);
        let pending = self.catalog.update(cx, |catalog, _| catalog.pending.take());
        if let Some(query) = pending {
            self.catalog
                .update(cx, |catalog, _| catalog.search.loading = false);
            if self.route == Route::Catalog(SearchType::Track, query.clone()) {
                self.ensure_catalog(&query, cx);
            } else {
                // An abandoned page runs its search again when reopened.
                self.catalog.update(cx, |catalog, _| catalog.query.clear());
            }
        }
    }
}
