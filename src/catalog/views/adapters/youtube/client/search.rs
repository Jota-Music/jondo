use serde_json::json;

use crate::catalog::domain::Video;
use crate::catalog::views::adapters::youtube::api::{
    CHANNEL_FILTER, PLAYLIST_FILTER, WEB_SEARCH_URL,
};
use crate::catalog::views::adapters::youtube::extract_playlists::extract_playlists;
use crate::catalog::views::adapters::youtube::extract_videos::{
    extract_channels, extract_videos, video_id_from_query,
};
use crate::library::domain::{Channel, Playlist};

use super::{CLIENTS, Youtube};

impl Youtube {
    pub async fn search(&self, query: &str) -> Result<Vec<Video>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        if let Some(video_id) = video_id_from_query(query) {
            let video = self.video(&video_id).await?;
            return Ok(vec![video]);
        }

        self.search_with(query, None, extract_videos, "YouTube search failed")
            .await
    }

    pub async fn search_channels(&self, query: &str) -> Result<Vec<Channel>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        self.search_with(
            query,
            Some(CHANNEL_FILTER),
            extract_channels,
            "YouTube channel search failed",
        )
        .await
    }

    pub async fn search_playlists(&self, query: &str) -> Result<Vec<Playlist>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        self.search_with(
            query,
            Some(PLAYLIST_FILTER),
            extract_playlists,
            "YouTube playlist search failed",
        )
        .await
    }

    /// The search every result kind runs: trim, then the same client rotation
    /// until one answers, and only the extractor and the filter differ.
    async fn search_with<T>(
        &self,
        query: &str,
        params: Option<&str>,
        extract: fn(&serde_json::Value) -> Vec<T>,
        failure: &str,
    ) -> Result<Vec<T>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let mut last_error = None;
        for client in CLIENTS {
            let mut payload = json!({
                "query": query,
                "context": {"client": self.context(client)},
                "contentCheckOk": true,
                "racyCheckOk": true,
            });
            if let Some(params) = params {
                payload["params"] = params.into();
            }

            match self.post(client, WEB_SEARCH_URL, payload, false).await {
                Ok(value) => return Ok(extract(&value)),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| failure.to_owned()))
    }
}
