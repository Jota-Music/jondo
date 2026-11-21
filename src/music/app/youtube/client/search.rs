use serde_json::json;

use crate::music::app::youtube::api::{CHANNEL_FILTER, PLAYLIST_FILTER, WEB_SEARCH_URL};
use crate::music::app::youtube::extract_playlists::extract_playlists;
use crate::music::app::youtube::extract_videos::{
    extract_channels, extract_videos, video_id_from_query,
};
use crate::music::domain::{Channel, Playlist, Video};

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

        let mut last_error = None;
        for client in CLIENTS {
            let payload = json!({
                "query": query,
                "context": {"client": self.context(client)},
                "contentCheckOk": true,
                "racyCheckOk": true,
            });
            match self.post(client, WEB_SEARCH_URL, payload, false).await {
                Ok(value) => return Ok(extract_videos(&value)),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| "YouTube search failed".to_owned()))
    }

    pub async fn search_channels(&self, query: &str) -> Result<Vec<Channel>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let mut last_error = None;
        for client in CLIENTS {
            let payload = json!({
                "query": query,
                "context": {"client": self.context(client)},
                "params": CHANNEL_FILTER,
                "contentCheckOk": true,
                "racyCheckOk": true,
            });
            match self.post(client, WEB_SEARCH_URL, payload, false).await {
                Ok(value) => return Ok(extract_channels(&value)),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| "YouTube channel search failed".to_owned()))
    }

    pub async fn search_playlists(&self, query: &str) -> Result<Vec<Playlist>, String> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let mut last_error = None;
        for client in CLIENTS {
            let payload = json!({
                "query": query,
                "context": {"client": self.context(client)},
                "params": PLAYLIST_FILTER,
                "contentCheckOk": true,
                "racyCheckOk": true,
            });
            match self.post(client, WEB_SEARCH_URL, payload, false).await {
                Ok(value) => return Ok(extract_playlists(&value)),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| "YouTube playlist search failed".to_owned()))
    }
}
