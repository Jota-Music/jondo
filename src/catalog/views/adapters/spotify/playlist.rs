use std::sync::Arc;

use librespot_protocol::playlist4_external::SelectedListContent;
use protobuf::Message;

use crate::catalog::domain::Source;
use crate::catalog::domain::id::id_to_hex;
use crate::library::domain::Playlist;

use super::api::*;
use super::{session::*, tracks::*};

pub async fn playlist(
    client: &reqwest::Client,
    session: &Arc<Session>,
    id: &str,
) -> Result<Playlist, String> {
    let started = std::time::Instant::now();
    let bytes = get_bytes(client, session, &format!("/playlist/v2/playlist/{id}")).await?;
    let metadata = started.elapsed();
    let content = SelectedListContent::parse_from_bytes(&bytes)
        .map_err(|error| format!("spotify playlist: {error}"))?;

    let attributes = content.attributes.get_or_default();
    let name = attributes.name.clone().unwrap_or_default();
    let cover = attributes.picture.as_deref().and_then(picture);
    let owner = content.owner_username.as_deref().and_then(non_empty);

    let uris: Vec<String> = content
        .contents
        .into_option()
        .map(|contents| {
            contents
                .items
                .iter()
                .map(|item| item.uri().to_owned())
                .filter(|uri| uri.starts_with("spotify:track:"))
                .collect()
        })
        .unwrap_or_default();

    let songs = tracks(client, session, &uris).await;
    log::info!(
        "spotify playlist {id}: metadata {metadata:?}, {} tracks in {:?}",
        songs.len(),
        started.elapsed()
    );
    let cover = cover.or_else(|| songs.iter().find_map(|song| song.cover.clone()));
    let covers = songs
        .iter()
        .filter_map(|song| song.cover.clone())
        .take(4)
        .collect();
    let length = content.length.unwrap_or(0).max(0) as u32;
    let track_count = if length > 0 {
        length
    } else {
        songs.len() as u32
    };

    Ok(Playlist {
        id: format!("spotify:playlist:{id}"),
        name,
        subtitle: owner.clone(),
        cover,
        covers,
        owner,
        source: Source::Spotify,
        songs,
        track_count,
        ..Default::default()
    })
}

pub(super) async fn metadata(
    client: &reqwest::Client,
    session: &Arc<Session>,
    kind: &str,
    id: &str,
) -> Result<Vec<u8>, String> {
    let gid = id_to_hex(crate::catalog::domain::id::bare(id));
    let response = authorized(session, "spotify metadata", || {
        client
            .get(format!("{SPCLIENT}/metadata/4/{kind}/{gid}"))
            .header(reqwest::header::ACCEPT, "application/octet-stream")
    })
    .await?;
    let status = response.status();
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("spotify metadata: {error}"))?;
    if !status.is_success() {
        return Err(format!("spotify metadata answered {status}"));
    }

    if bytes.is_empty() {
        return Err("spotify metadata: empty response".to_owned());
    }

    Ok(bytes.to_vec())
}
