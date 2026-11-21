use crate::music::app::youtube::api::{BROWSER_AGENT, LIBRARY_PAGE};
use crate::music::app::youtube::cookies::sapisid_hash;
use crate::music::app::youtube::extract_playlists::{extract_library, initial_data, origin};
use crate::music::domain::Playlist;
use crate::shared::kernel::app::mutex;
use crate::shared::refresh::{AFTER, stale};

use super::{EXPIRED, Youtube};

/// The playlists a cache entry holds, in the shape the pages read.
fn from_summaries(entries: &[crate::shared::storage::cache::wire::Summary]) -> Vec<Playlist> {
    entries
        .iter()
        .cloned()
        .map(crate::shared::storage::cache::wire::Summary::into_domain)
        .collect()
}

impl Youtube {
    pub async fn library(&self) -> Result<Vec<Playlist>, String> {
        if !self.full() {
            return Err("YouTube asks for a signed-in session".to_owned());
        }

        let cached = crate::shared::storage::cache::get_with_meta::<
            Vec<crate::shared::storage::cache::wire::Summary>,
        >("youtube/library");
        if let Some((entries, saved)) = &cached
            && !stale(*saved, AFTER)
        {
            return Ok(from_summaries(entries));
        }

        let fetched = self.fetch_library().await;
        match fetched {
            Ok(playlists) => Ok(playlists),
            // A session YouTube no longer accepts has to reach the caller: it is
            // what starts the re-import. Any other failure falls back to the list
            // the last pass saved, so a bad network does not empty the shelf.
            Err(error) if crate::music::youtube::expired(&error) => Err(error),
            Err(error) => match &cached {
                Some((entries, _)) => {
                    log::warn!("youtube: library: {error}; using the saved copy");
                    Ok(from_summaries(entries))
                }
                None => Err(error),
            },
        }
    }

    async fn fetch_library(&self) -> Result<Vec<Playlist>, String> {
        let origin = origin(LIBRARY_PAGE);
        let mut request = self
            .http
            .get(LIBRARY_PAGE)
            .header(reqwest::header::USER_AGENT, BROWSER_AGENT)
            .header(reqwest::header::ACCEPT_LANGUAGE, "en-US,en;q=0.9");

        if let Some(session) = mutex::lock(&self.session).as_ref()
            && let Some(hash) = sapisid_hash(&session.cookies, &origin)
        {
            request = request
                .header(reqwest::header::COOKIE, &session.cookies)
                .header("X-Goog-AuthUser", "0")
                .header("X-Origin", &origin)
                .header(reqwest::header::AUTHORIZATION, hash);
        }

        let response = request.send().await.map_err(|error| error.to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("YouTube answered {status}"));
        }

        let html = response.text().await.map_err(|error| error.to_string())?;
        let data = initial_data(&html).ok_or_else(|| "YouTube answered no playlists".to_owned())?;
        if data.get("contents").is_none() {
            return Err(EXPIRED.to_owned());
        }

        let playlists = extract_library(&data);
        let summaries: Vec<crate::shared::storage::cache::wire::Summary> = playlists
            .iter()
            .map(crate::shared::storage::cache::wire::Summary::from)
            .collect();
        let _ = crate::shared::storage::cache::put("youtube/library", &summaries, None);

        Ok(playlists)
    }
}
