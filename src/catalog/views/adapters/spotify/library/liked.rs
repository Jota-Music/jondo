use std::sync::Arc;

use librespot_protocol::playlist4_external::SelectedListContent;
use protobuf::Message;

use crate::catalog::domain::Source;
use crate::catalog::views::adapters::spotify::{api::*, session::*, tracks::*};
use crate::library::domain::Playlist;

use super::context::context_uris;

pub async fn library(
    client: &reqwest::Client,
    session: &Arc<Session>,
) -> Result<Vec<Playlist>, String> {
    let username = session.username();
    if username.is_empty() {
        return Err("Sign in to Spotify again".to_owned());
    }

    let mut playlists = vec![Playlist {
        id: crate::catalog::domain::id::playlist(&format!("spotify:user:{username}:collection")),
        cover: Some(LIKED_COVER.to_owned()),
        source: Source::Spotify,
        ..Default::default()
    }];
    let liked = {
        let client = client.clone();
        let session = session.clone();
        let username = username.clone();
        tokio::spawn(async move { liked_count(&client, &session, &username).await })
    };

    let mut from = 0usize;

    loop {
        let path = format!(
            "/playlist/v2/user/{username}/rootlist?decorate=revision,attributes,length,owner,status_code&from={from}&length=200"
        );
        let bytes = get_bytes(client, session, &path).await?;
        let content = SelectedListContent::parse_from_bytes(&bytes)
            .map_err(|error| format!("spotify library: {error}"))?;
        let Some(contents) = content.contents.into_option() else {
            break;
        };

        let count = contents.items.len();
        for (item, meta) in contents.items.iter().zip(contents.meta_items.iter()) {
            let uri = item.uri();
            let Some((_, id)) = uri.rsplit_once(":playlist:") else {
                continue;
            };

            if !matches!(meta.status_code(), 0 | 200) {
                continue;
            }

            let attributes = meta.attributes.get_or_default();
            let name = attributes.name.clone().unwrap_or_default();
            let cover = attributes.picture.as_deref().and_then(picture);
            let owner = non_empty(meta.owner_username());

            playlists.push(Playlist {
                id: format!("spotify:playlist:{id}"),
                name,
                subtitle: owner.clone(),
                cover,
                owner,
                source: Source::Spotify,
                track_count: u32::try_from(meta.length()).unwrap_or_default(),
                ..Default::default()
            });
        }

        if count == 0 || !contents.truncated() {
            break;
        }

        from += count;
    }

    playlists[0].track_count = liked.await.unwrap_or(0);
    enrich_covers(client, session, &mut playlists).await;
    Ok(playlists)
}

/// The rootlist carries no entry for Liked Songs, so its size comes from the
/// user's collection list, the same shape as a playlist.
async fn liked_count(client: &reqwest::Client, session: &Arc<Session>, username: &str) -> u32 {
    let path = format!(
        "/playlist/v2/user/{username}/collection?decorate=revision,attributes,length&from=0&length=1"
    );
    let Ok(bytes) = get_bytes(client, session, &path).await else {
        return 0;
    };

    length(&bytes)
}

pub(crate) fn length(bytes: &[u8]) -> u32 {
    let Ok(content) = SelectedListContent::parse_from_bytes(bytes) else {
        return 0;
    };

    u32::try_from(content.length.unwrap_or(0)).unwrap_or_default()
}

/// Liked Songs is a user-scoped context, not a playlist in the rootlist, so it
/// is resolved through the same endpoint a search uses.
pub async fn liked(client: &reqwest::Client, session: &Arc<Session>) -> Result<Playlist, String> {
    let username = session.username();
    if username.is_empty() {
        return Err("Sign in to Spotify again".to_owned());
    }

    let id = crate::catalog::domain::id::playlist(&format!("spotify:user:{username}:collection"));
    let uris = context_uris(client, session, &super::super::api_uri(&id)).await?;
    let songs = tracks(client, session, &uris).await;
    let track_count = songs.len() as u32;
    Ok(Playlist {
        id,
        cover: Some(LIKED_COVER.to_owned()),
        source: Source::Spotify,
        songs,
        track_count,
        ..Default::default()
    })
}

async fn enrich_covers(
    client: &reqwest::Client,
    session: &Arc<Session>,
    playlists: &mut [Playlist],
) {
    let mut set = tokio::task::JoinSet::new();

    for (index, playlist) in playlists.iter().enumerate().take(32) {
        if playlist.cover.is_some() {
            continue;
        }

        let Some(id) = playlist
            .id
            .strip_prefix("spotify:playlist:")
            .map(str::to_owned)
        else {
            continue;
        };

        let client = client.clone();
        let session = session.clone();
        set.spawn(async move { (index, first_cover(&client, &session, &id).await) });
    }

    while let Some(result) = set.join_next().await {
        if let Ok((index, Some(cover))) = result
            && let Some(playlist) = playlists.get_mut(index)
        {
            playlist.cover = Some(cover);
        }
    }
}

async fn first_cover(client: &reqwest::Client, session: &Arc<Session>, id: &str) -> Option<String> {
    // Only the first items are read, so the playlist is asked the way the app
    // asks the rootlist: a window, not the whole list. Without the window the
    // library page downloaded every playlist it wanted a cover for.
    let path =
        format!("/playlist/v2/playlist/{id}?decorate=revision,attributes,length&from=0&length=8");
    let bytes = get_bytes(client, session, &path).await.ok()?;
    let content = SelectedListContent::parse_from_bytes(&bytes).ok()?;
    let uri = content
        .contents
        .into_option()?
        .items
        .iter()
        .find(|item| item.uri().starts_with("spotify:track:"))?
        .uri()
        .to_owned();

    track_batch(client, session, std::slice::from_ref(&uri))
        .await
        .ok()?
        .into_iter()
        .next()?
        .cover
}
