use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::shared::music::app::spotify::{hex_to_base62, id_to_hex};
use crate::shared::music::domain::{Song, Source, id};

// The relay forwards frames between the web and native members, so the wire
// shape has to stay the web client's: a Song carries an album object, artist
// objects and a flat youtubeId. The native model is flatter, so a room message
// is converted on the way in and on the way out instead of leaking one app's
// storage shape into the other's.

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct WireSong {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub duration: u32,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub share: Share,
    #[serde(default, deserialize_with = "album")]
    pub album: Album,
    #[serde(default, deserialize_with = "artists")]
    pub artists: Vec<Artist>,
    #[serde(default, rename = "youtubeId", skip_serializing_if = "Option::is_none")]
    pub youtube_id: Option<String>,
    #[serde(
        default,
        rename = "playlistId",
        skip_serializing_if = "Option::is_none"
    )]
    pub playlist_id: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub broken: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Share {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Album {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default, deserialize_with = "strings")]
    pub covers: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub year: u32,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Artist {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn album<'de, D>(deserializer: D) -> Result<Album, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<Value>::deserialize(deserializer)?;
    Ok(match raw {
        Some(Value::String(title)) => Album {
            title,
            ..Default::default()
        },
        Some(Value::Object(map)) => serde_json::from_value(Value::Object(map)).unwrap_or_default(),
        _ => Album::default(),
    })
}

fn artists<'de, D>(deserializer: D) -> Result<Vec<Artist>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<Value>::deserialize(deserializer)?;
    let Some(Value::Array(items)) = raw else {
        return Ok(Vec::new());
    };

    Ok(items
        .into_iter()
        .filter_map(|item| match item {
            Value::String(name) => Some(Artist {
                name,
                ..Default::default()
            }),
            Value::Object(map) => {
                let mut artist: Artist =
                    serde_json::from_value(Value::Object(map)).unwrap_or_default();
                artist.id = artist.id.trim().to_owned();
                Some(artist)
            }
            _ => None,
        })
        .collect())
}

fn strings<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<Vec<Value>>::deserialize(deserializer)?;
    Ok(raw
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| item.as_str().map(str::to_owned))
        .collect())
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playback {
    #[serde(default)]
    pub song_id: String,
    #[serde(default)]
    pub song: Option<WireSong>,
    #[serde(default)]
    pub youtube_id: Option<String>,
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub shuffle: Option<bool>,
    #[serde(default)]
    pub repeat: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub binary: Option<String>,
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub position_ms: f64,
    #[serde(default)]
    pub at: Option<i64>,
    #[serde(default)]
    #[serde(rename = "gen")]
    pub generation: Option<String>,
    #[serde(default)]
    pub epoch: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Control {
    pub action: String,
    #[serde(default)]
    pub position_ms: f64,
    #[serde(default)]
    pub on: Option<bool>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub songs: Vec<WireSong>,
    #[serde(default)]
    pub at: usize,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub youtube_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t")]
pub enum ServerMessage {
    #[serde(rename = "role")]
    Role { role: String },
    #[serde(rename = "members")]
    Members {
        count: usize,
        #[serde(default)]
        epoch: String,
    },
    #[serde(rename = "pong")]
    Pong { id: u64, at: i64, echo: i64 },
    #[serde(rename = "play")]
    Play {
        #[serde(rename = "gen")]
        generation: String,
        #[serde(default)]
        epoch: String,
        at: i64,
        #[serde(default, rename = "positionMs")]
        position_ms: f64,
    },
    #[serde(rename = "sync")]
    Sync(Playback),
    #[serde(rename = "snapshot")]
    Snapshot {
        echo: i64,
        at: i64,
        #[serde(default)]
        queue: Option<Vec<WireSong>>,
        #[serde(default)]
        state: Option<Playback>,
    },
    #[serde(rename = "join")]
    Join {
        at: i64,
        #[serde(default)]
        t1: i64,
        from: String,
    },
    #[serde(rename = "queue")]
    Queue { data: String },
    #[serde(rename = "control")]
    Control(Control),
    #[serde(rename = "prepare")]
    Prepare(Playback),
    #[serde(rename = "error")]
    Error { reason: String },
}

impl From<&Song> for WireSong {
    fn from(song: &Song) -> Self {
        let album_id = song.album_id.clone().unwrap_or_default();
        let cover = song.cover.clone();
        Self {
            id: song.id.clone(),
            name: song.name.clone(),
            duration: song.duration,
            url: song_url(song),
            share: Share {
                id: share_id(song),
                url: share_url(song),
            },
            album: Album {
                id: public(&album_id),
                title: song.album.clone(),
                url: if song.source == Source::Spotify {
                    public(&album_id)
                } else {
                    String::new()
                },
                covers: cover.into_iter().collect(),
                year: song.album_year,
            },
            artists: song
                .artists
                .iter()
                .enumerate()
                .filter(|(_, name)| !name.is_empty())
                .map(|(index, name)| Artist {
                    id: public(&song.artist_ids.get(index).cloned().unwrap_or_default()),
                    name: name.clone(),
                    source: source_name(song.source),
                })
                .collect(),
            youtube_id: song.video().map(str::to_owned),
            playlist_id: song
                .playlist_id
                .clone()
                .filter(|id| !id.is_empty())
                .map(|id| id::public_playlist(&id)),
            broken: song.broken,
        }
    }
}

impl From<WireSong> for Song {
    fn from(song: WireSong) -> Self {
        let source = if song.id.starts_with("spotify:") {
            Source::Spotify
        } else if song.id.starts_with("youtube:") {
            Source::YouTube
        } else {
            Source::Local
        };

        let youtube_id = song
            .youtube_id
            .filter(|id| !id.is_empty())
            .or_else(|| song.id.strip_prefix("youtube:track:").map(str::to_owned))
            .filter(|id| !id.is_empty())
            // The app keeps the composed form; the wire carries the bare one.
            .map(|id| id::video(&id));
        let (artists, artist_ids) = song
            .artists
            .into_iter()
            .filter(|artist| !artist.name.is_empty())
            .map(|artist| {
                let id = stored_artist(&artist);
                (artist.name, id)
            })
            .unzip();
        Self {
            id: song.id,
            name: song.name,
            artists,
            album: song.album.title,
            album_id: (!song.album.id.is_empty()).then(|| stored(&song.album.id)),
            album_year: song.album.year,
            playlist_id: song
                .playlist_id
                .filter(|id| !id.is_empty())
                .map(|id| id::playlist(&id)),
            artist_ids,
            cover: song.album.covers.into_iter().next(),
            duration: song.duration,
            source,
            video_id: youtube_id,
            uri: (!song.url.is_empty()).then_some(song.url),
            broken: song.broken,
        }
    }
}

/// The wire carries the ids the other clients can open: a Spotify gid is 32 hex
/// inside this app and base62 on the wire, which is the form Jota asks its API
/// with, and a channel keeps the app's own `youtube:channel:` prefix, completed
/// on the way out when the stored copy held only the bare id. A track id is
/// base62 on both sides and is left alone.
fn public(id: &str) -> String {
    // A channel travels with the app's own prefix, which is the same in both
    // clients; an id that arrived bare is completed, never stripped.
    if is_channel(id) {
        return id::channel(id);
    }
    let Some((prefix, bare)) = split_spotify(id) else {
        return id.to_owned();
    };
    if bare.len() == 32 && bare.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return format!("{prefix}{}", hex_to_base62(bare));
    }
    id.to_owned()
}

/// The app keeps 32 hex gids, so the public id that arrives on the wire is
/// turned back into one before it is stored.
fn stored(id: &str) -> String {
    let Some((prefix, bare)) = split_spotify(id) else {
        return id.to_owned();
    };
    format!("{prefix}{}", id_to_hex(bare))
}

/// A channel is stored with the app's own prefix, whichever of the two forms
/// the sender used: a bare channel id or the same one already prefixed.
fn stored_artist(artist: &Artist) -> String {
    let id = artist.id.trim();
    if artist.source == "youtube" || id.starts_with("youtube:") || is_channel(id) {
        return id::channel(id);
    }
    stored(id)
}

fn is_channel(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("UC") else {
        return false;
    };
    rest.len() == 22
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn source_name(source: Source) -> String {
    match source {
        Source::YouTube => "youtube".to_owned(),
        _ => String::new(),
    }
}

fn split_spotify(id: &str) -> Option<(&'static str, &str)> {
    for prefix in ["spotify:album:", "spotify:artist:"] {
        if let Some(bare) = id.strip_prefix(prefix) {
            return Some((prefix, bare));
        }
    }
    None
}

pub fn songs(items: &[Song]) -> Vec<WireSong> {
    items.iter().map(WireSong::from).collect()
}

pub fn unwrap_songs(items: Vec<WireSong>) -> Vec<Song> {
    items.into_iter().map(Song::from).collect()
}

fn song_url(song: &Song) -> String {
    if let Some(video) = song.video() {
        return format!("https://www.youtube.com/watch?v={video}");
    }

    song.uri.clone().unwrap_or_else(|| song.id.clone())
}

fn share_id(song: &Song) -> String {
    if let Some(video) = song.video() {
        return format!("youtube:track:{video}");
    }

    song.id.clone()
}

fn share_url(song: &Song) -> String {
    if let Some(video) = song.video() {
        return format!("https://www.youtube.com/watch?v={video}");
    }

    if let Some(id) = song.id.strip_prefix("spotify:track:") {
        return format!("https://open.spotify.com/track/{id}");
    }

    String::new()
}

#[cfg(test)]
#[path = "wire.test.rs"]
mod tests;
