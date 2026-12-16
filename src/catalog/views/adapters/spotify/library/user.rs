use std::sync::Arc;

use crate::catalog::domain::Source;
use crate::catalog::views::adapters::spotify::session::*;
use crate::library::domain::{Playlist, UserView};
use crate::settings::views::storage::cache::{self, wire};
use crate::settings::views::storage::library::{library_name, save_summaries};

use super::liked::library;
use super::profile::{cover_url, escape, profile_json};

pub(super) async fn profile(
    client: &reqwest::Client,
    session: &Arc<Session>,
    username: &str,
) -> Result<(String, Option<String>), String> {
    let value = profile_json(
        client,
        session,
        &format!("/user-profile-view/v3/profile/{}", escape(username)),
    )
    .await?;
    let name = value
        .get("name")
        .and_then(|name| name.as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(username)
        .to_owned();
    let image = value
        .get("image_url")
        .and_then(|image| image.as_str())
        .and_then(cover_url)
        .or_else(|| {
            value
                .get("images")
                .and_then(|images| images.as_array())
                .and_then(|images| images.first())
                .and_then(|image| image.get("url"))
                .and_then(|url| url.as_str())
                .and_then(cover_url)
        });
    Ok((name, image))
}

pub(super) async fn public_playlists(
    client: &reqwest::Client,
    session: &Arc<Session>,
    username: &str,
) -> Result<Vec<Playlist>, String> {
    let value = profile_json(
        client,
        session,
        &format!(
            "/user-profile-view/v3/profile/{}/playlists",
            escape(username)
        ),
    )
    .await?;
    let playlists = value
        .get("public_playlists")
        .and_then(|playlists| playlists.as_array())
        .map(|playlists| {
            playlists
                .iter()
                .filter_map(|playlist| {
                    let uri = playlist.get("uri").and_then(|uri| uri.as_str())?;
                    let (_, id) = uri.rsplit_once(":playlist:")?;
                    Some(Playlist {
                        id: format!("spotify:playlist:{id}"),
                        name: playlist
                            .get("name")
                            .and_then(|name| name.as_str())
                            .unwrap_or_default()
                            .to_owned(),
                        subtitle: playlist
                            .get("owner_name")
                            .and_then(|owner| owner.as_str())
                            .map(str::to_owned),
                        owner: playlist
                            .get("owner_name")
                            .and_then(|owner| owner.as_str())
                            .map(str::to_owned),
                        cover: playlist
                            .get("image_url")
                            .and_then(|image| image.as_str())
                            .and_then(cover_url),
                        source: Source::Spotify,
                        ..Default::default()
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(playlists)
}

/// The profile and playlists a user has in the cache, and when the profile was
/// saved. Both are needed: the page shows who it is and what it published.
pub fn cached_user(username: &str) -> Option<(UserView, i64)> {
    let username = crate::catalog::domain::id::bare(username);
    let (stored, saved) = cache::get_with_meta::<wire::Profile>(&format!(
        "spotify/users/{}",
        username.to_lowercase()
    ))?;
    let summaries = cache::get::<Vec<wire::Summary>>(&format!("spotify/library/{username}"))?;

    Some((
        UserView {
            username: stored.username,
            name: stored.display_name,
            image: (!stored.image_url.is_empty()).then_some(stored.image_url),
            playlists: summaries
                .into_iter()
                .map(wire::Summary::into_domain)
                .collect(),
        },
        saved,
    ))
}

pub async fn user(
    client: &reqwest::Client,
    session: &Arc<Session>,
    username: &str,
) -> Result<UserView, String> {
    let username = crate::catalog::domain::id::bare(username);
    let profile_name = format!("spotify/users/{}", username.to_lowercase());
    let library_key = library_name(username);

    let (profile, playlists) = tokio::join!(profile(client, session, username), async {
        if username.eq_ignore_ascii_case(&session.username())
            && let Ok(playlists) = library(client, session).await
        {
            return Ok(playlists);
        }

        public_playlists(client, session, username).await
    });
    let (name, image) = profile.unwrap_or_else(|_| (username.to_owned(), None));
    let playlists = playlists?;

    let stored = wire::Profile {
        username: username.to_owned(),
        display_name: name.clone(),
        image_url: image.clone().unwrap_or_default(),
    };
    if let Err(error) = cache::put(&profile_name, &stored, None) {
        log::debug!("spotify user: {error}");
    }
    if let Err(error) = save_summaries(&library_key, &playlists) {
        log::debug!("spotify user playlists: {error}");
    }

    Ok(UserView {
        username: username.to_owned(),
        name,
        image,
        playlists,
    })
}
