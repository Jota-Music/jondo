use std::time::Duration;

use crate::shared::kernel::app::format::hex;

/// The context the Spotify API asks for. The app names a playlist
/// `{platform}:{type}:{id}`, and the API names the same two things its own
/// way: the liked songs of a user and a radio around a track.
pub(crate) fn api_uri(id: &str) -> String {
    if let Some(user) = id.strip_prefix("spotify:collection:") {
        return format!("spotify:user:{user}:collection");
    }

    if let Some(track) = id.strip_prefix("spotify:radio:") {
        return format!("spotify:radio:track:{track}");
    }

    id.to_owned()
}

/// The device id Spotify sees. It survives launches, because a new one registers
/// a new device on the account.
pub fn device() -> String {
    let mut bytes = [0u8; 20];
    rand::RngCore::fill_bytes(&mut rand::rng(), &mut bytes);
    hex(&bytes)
}

pub const CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";
pub(super) const IMAGE_HOST: &str = "https://i.scdn.co/image/";
pub(super) const SPCLIENT: &str = "https://spclient.wg.spotify.com";
pub(super) const LIKED_COVER: &str = "https://misc.scdn.co/liked-songs/liked-songs-640.png";
pub(super) const AUTH_URL: &str = "https://accounts.spotify.com/authorize";
pub(super) const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
pub(super) const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

pub(super) const SCOPES: &[&str] = &[
    "playlist-read",
    "playlist-read-collaborative",
    "playlist-read-private",
    "streaming",
    "user-library-read",
    "user-read-private",
];
