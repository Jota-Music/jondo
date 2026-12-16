use std::collections::HashSet;
use std::time::Instant;

use serde_json::{Value, json};

use crate::catalog::domain::Source;
use crate::catalog::views::adapters::youtube::api::BROWSE_URL;
use crate::catalog::views::adapters::youtube::extract_playlists::{
    collect_playlist_videos, find_continuation,
};
use crate::catalog::views::adapters::youtube::extract_videos::{
    browse_id, renderer_text, thumbnails,
};
use crate::library::domain::Playlist;

use super::{CLIENTS, WEB, Youtube};

impl Youtube {
    pub async fn playlist(&self, id: &str) -> Result<Playlist, String> {
        let id = id
            .trim()
            .strip_prefix("youtube:playlist:")
            .unwrap_or(id.trim())
            .to_owned();
        if id.is_empty() {
            return Err("playlist is required".to_owned());
        }

        let mut songs = Vec::new();
        let mut seen = HashSet::new();
        let mut name = String::new();
        let mut owner = String::new();
        let mut owner_id = None;
        let mut cover = None;
        let mut continuation = None;
        let mut previous = None;

        let signed = self.signed_in();
        let client = if signed { WEB } else { CLIENTS[0] };
        let started = Instant::now();

        for page in 0..10 {
            let payload = if let Some(token) = &continuation {
                json!({
                    "context": {"client": self.context(client)},
                    "continuation": token,
                })
            } else {
                json!({
                    "context": {"client": self.context(client)},
                    "browseId": format!("VL{id}"),
                })
            };

            let value = match self.post(client, BROWSE_URL, payload.clone(), signed).await {
                Ok(value) => value,
                Err(error) if page == 0 && signed => {
                    match self.post(CLIENTS[0], BROWSE_URL, payload, false).await {
                        Ok(value) => value,
                        Err(_) => return Err(error),
                    }
                }
                Err(error) if page == 0 => return Err(error),
                Err(_) => break,
            };

            if name.is_empty() {
                name = value
                    .pointer("/header/playlistHeaderRenderer/title")
                    .and_then(renderer_text)
                    .or_else(|| {
                        value
                            .pointer("/metadata/playlistMetadataRenderer/title")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .or_else(|| {
                        value
                            .pointer("/header/pageHeaderRenderer/pageTitle")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .unwrap_or_default();
            }

            if owner.is_empty() {
                owner = value
                    .pointer("/header/playlistHeaderRenderer/ownerText")
                    .and_then(renderer_text)
                    .unwrap_or_default();
            }

            if owner_id.is_none() {
                owner_id = value
                    .pointer("/header/playlistHeaderRenderer/ownerText")
                    .and_then(browse_id);
            }

            if cover.is_none() {
                cover = value
                    .pointer(
                        "/header/playlistHeaderRenderer/banner/heroPlaylistThumbnailRenderer/thumbnail",
                    )
                    .and_then(|thumbnail| thumbnails(Some(thumbnail)));
            }

            let before = songs.len();
            collect_playlist_videos(&value, &owner, &name, &mut songs, &mut seen);
            if songs.len() == before && page > 0 {
                break;
            }

            continuation = find_continuation(&value);
            if continuation.is_none() || continuation == previous {
                break;
            }

            previous = continuation.clone();
        }

        log::info!(
            "youtube playlist {id}: {} songs in {:?}",
            songs.len(),
            started.elapsed()
        );

        if name.is_empty() {
            name = id.clone();
        }

        if cover.is_none() {
            cover = songs.first().and_then(|song| song.cover.clone());
        }

        for song in &mut songs {
            song.playlist_id = Some(crate::catalog::domain::id::playlist(&format!(
                "youtube:playlist:{id}"
            )));
        }

        let count = songs.len() as u32;
        let playlist = Playlist {
            id: crate::catalog::domain::id::playlist(&format!("youtube:playlist:{id}")),
            name,
            subtitle: (!owner.is_empty()).then(|| owner.clone()),
            cover,
            covers: Vec::new(),
            source: Source::YouTube,
            owner: (!owner.is_empty()).then_some(owner),
            owner_id,
            songs,
            track_count: count,
            loading: false,
        };

        Ok(playlist)
    }
}
