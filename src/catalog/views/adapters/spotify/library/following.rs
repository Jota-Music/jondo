use std::sync::Arc;

use crate::catalog::domain::Source;
use crate::catalog::views::adapters::spotify::session::*;
use crate::library::domain::{Follow, FollowKind};
use crate::settings::views::storage::cache::{self, wire};

use super::profile::{cover_url, escape, profile_json};

pub async fn following(
    client: &reqwest::Client,
    session: &Arc<Session>,
    username: &str,
) -> Result<Vec<Follow>, String> {
    if username.is_empty() {
        return Err("Sign in to Spotify again".to_owned());
    }

    let name = format!("spotify/follows/{username}");
    if let Some(cached) = cache::get::<Vec<wire::Follow>>(&name) {
        return Ok(cached.into_iter().map(Into::into).collect());
    }

    let value = profile_json(
        client,
        session,
        &format!(
            "/user-profile-view/v3/profile/{}/following",
            escape(username)
        ),
    )
    .await?;

    let mut follows = Vec::new();
    for profile in value
        .get("profiles")
        .and_then(|profiles| profiles.as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let uri = profile
            .get("uri")
            .and_then(|uri| uri.as_str())
            .unwrap_or_default();
        let (kind, id) = if let Some(id) = uri.strip_prefix("spotify:artist:") {
            (FollowKind::Artist, id)
        } else if let Some(id) = uri.strip_prefix("spotify:user:") {
            (FollowKind::User, id)
        } else {
            continue;
        };

        if id.is_empty() {
            continue;
        }

        // Spotify profile responses have used both the profile-view fields
        // (`name`, `image_url`) and the public profile shape (`display_name`,
        // `images`). Keep the richer values here so the shelf does not have to
        // wait for a separate user lookup to show labels and avatars.
        let name = profile
            .get("name")
            .and_then(|name| name.as_str())
            .filter(|name| !name.trim().is_empty())
            .or_else(|| profile.get("display_name")?.as_str())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(id)
            .to_owned();
        let image = profile
            .get("image_url")
            .and_then(|image| image.as_str())
            .and_then(cover_url)
            .or_else(|| {
                profile
                    .get("images")
                    .and_then(|images| images.as_array())
                    .and_then(|images| {
                        images.iter().find_map(|image| {
                            image
                                .get("url")
                                .and_then(|url| url.as_str())
                                .and_then(cover_url)
                        })
                    })
            });

        follows.push(Follow {
            id: crate::library::domain::Follow::key(kind, id),
            name,
            image,
            kind,
            source: Some(Source::Spotify),
        });
    }

    if let Err(error) = cache::put(
        &name,
        &follows.iter().map(wire::Follow::from).collect::<Vec<_>>(),
        None,
    ) {
        log::debug!("spotify follows: {error}");
    }

    Ok(follows)
}

pub async fn friends(
    client: &reqwest::Client,
    session: &Arc<Session>,
) -> Result<Vec<String>, String> {
    let username = session.username();
    let name = format!("spotify/friends/{username}");
    if let Some(cached) = cache::get::<Vec<String>>(&name) {
        return Ok(cached);
    }

    let value = profile_json(client, session, "/presence-view/v1/buddylist").await?;
    let mut seen = std::collections::HashSet::new();
    let mut friends = Vec::new();
    for friend in value
        .get("friends")
        .and_then(|friends| friends.as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        let user = friend.get("user");
        let uri = user
            .and_then(|user| user.get("uri"))
            .and_then(|uri| uri.as_str())
            .unwrap_or_default();
        let name = user
            .and_then(|user| user.get("name"))
            .and_then(|name| name.as_str())
            .unwrap_or_default();
        let handle = uri.strip_prefix("spotify:user:").unwrap_or(name).trim();
        if handle.is_empty() || !seen.insert(handle.to_lowercase()) {
            continue;
        }

        friends.push(handle.to_owned());
    }

    if let Err(error) = cache::put(&name, &friends, None) {
        log::debug!("spotify friends: {error}");
    }

    Ok(friends)
}
