use std::sync::Arc;

use crate::catalog::app::Catalog;
use crate::catalog::views::adapters::spotify::Session;
use crate::shared::kernel::app::Pending;
use crate::shared::refresh::AFTER;
use crate::shell::Event;
use crate::shell::views::App;

pub mod album;
pub mod artist;
pub mod channel;
pub mod user;

impl App {
    /// A page that paints its cached copy first and then fetches: the copy and
    /// the request are the same for every cached entity, only the slot differs.
    pub(super) fn ensure_entity<T>(
        &mut self,
        id: &str,
        slot: fn(&Catalog) -> &Pending<String, T>,
        slot_mut: fn(&mut Catalog) -> &mut Pending<String, T>,
        disk: Option<(T, i64)>,
        load: fn(&mut Self, &str, &mut gpui::App),
        cx: &mut gpui::App,
    ) {
        if slot(self.catalog.read(cx)).waiting(id) {
            return;
        }

        if !self.catalog.update(cx, |catalog, _| {
            slot_mut(catalog).paint(id.to_owned(), disk, AFTER)
        }) {
            return;
        }

        load(self, id, cx);
    }

    /// The same entity again, over the copy already on screen: no skeleton, and
    /// no second request while one is in flight.
    pub(crate) fn reload_entity<T>(
        &mut self,
        id: &str,
        slot: fn(&Catalog) -> &Pending<String, T>,
        load: fn(&mut Self, &str, &mut gpui::App),
        cx: &mut gpui::App,
    ) {
        if slot(self.catalog.read(cx)).loading(id) {
            return;
        }

        load(self, id, cx);
    }

    /// Loads a Spotify entity the way every page does: the session it needs,
    /// the slot that marks the fetch, and the event that carries the answer.
    pub(super) fn load_spotify<T, F, Fut>(
        &mut self,
        key: &str,
        fetch: fn(&mut Catalog, &str) -> bool,
        request: F,
        event: fn(String, Result<T, String>) -> Event,
        cx: &mut gpui::App,
    ) where
        T: 'static,
        F: FnOnce(reqwest::Client, Arc<Session>, String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<T, String>> + Send + 'static,
    {
        let Some(session) = self.settings.read(cx).auth.clone() else {
            return;
        };

        if !self.catalog.update(cx, |catalog, _| fetch(catalog, key)) {
            return;
        }

        let id = key.to_owned();
        let http = self.http.clone();
        self.jobs.spawn(async move {
            let result = request(http, session, id.clone()).await;
            event(id, result)
        });
    }

    pub(super) fn entity<T: Clone>(
        &self,
        id: &str,
        slot: fn(&Catalog) -> &Pending<String, T>,
        cx: &gpui::App,
    ) -> Option<T> {
        slot(self.catalog.read(cx)).value(id).cloned()
    }
}
