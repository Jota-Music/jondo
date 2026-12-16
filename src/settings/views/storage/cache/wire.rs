//! The JSON Jota writes into its cache, so both apps store the same contract.
//!
//! Jondo's own models carry more than the cache holds (a song's playlist, a
//! playlist's mosaic, a stream's user agent). These are the shapes a file
//! holds, and the conversions back fill in what the source can say again: the
//! id comes from the cache key, the agent from the client that resolved the
//! stream, the mosaic from the songs.

use serde::{Deserialize, Serialize};

use crate::library::domain::covers;

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Where a song is shared from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Share {
    pub id: String,
    pub url: String,
}

/// The album a song belongs to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    #[serde(rename = "title")]
    pub name: String,
    pub url: String,
    pub covers: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub year: u32,
}

/// One of the artists credited on a song.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Artist {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

/// A track, as Jota caches it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub url: String,
    pub name: String,
    pub duration: u32,
    pub share: Share,
    pub album: Album,
    pub artists: Vec<Artist>,
    #[serde(
        rename = "youtubeId",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub video_id: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub broken: bool,
}

/// A playlist, as Jota caches it. The id is the cache key, not a field.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner: String,
    #[serde(rename = "ownerId", default, skip_serializing_if = "String::is_empty")]
    pub owner_id: String,
    /// The count the source reported, which can be larger than the songs that
    /// resolved. Zero on a file written before it was kept.
    #[serde(default)]
    pub track_count: u32,
    pub songs: Vec<Song>,
}

/// A playlist and the Spotify revision it was fetched at, so a refresh can tell
/// whether the playlist changed. Jondo does not track the revision yet, so it
/// writes the empty one, which Jota reads as "nothing to compare".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Revisioned {
    pub revision: String,
    pub playlist: Playlist,
}

/// A playlist of a library, without its songs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner: String,
}

/// A signed stream URL, as Jota caches it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Audio {
    pub url: String,
    pub duration: u32,
    #[serde(rename = "expireAt")]
    pub expire_at: i64,
    #[serde(rename = "videoId")]
    pub video_id: String,
    #[serde(
        rename = "clientName",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub client_name: String,
}

/// A public profile, as Jota describes it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "imageUrl", default, skip_serializing_if = "String::is_empty")]
    pub image_url: String,
}

/// A YouTube channel, as Jota describes it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub avatar: String,
}

/// One follow, as Jota caches it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Follow {
    pub id: String,
    pub name: String,
    #[serde(rename = "imageUrl", default, skip_serializing_if = "String::is_empty")]
    pub image_url: String,
    pub kind: String,
}

/// An artist and the tracks that head the page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArtistInfo {
    pub name: String,
    pub uri: String,
    #[serde(rename = "imageUrl", default, skip_serializing_if = "String::is_empty")]
    pub image_url: String,
    pub tracks: Vec<Song>,
}

/// An album without its songs, as the discography lists it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AlbumSummary {
    pub id: String,
    pub name: String,
    pub year: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover: String,
    pub group: String,
}

/// Everything an artist released, in one file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Discography {
    pub name: String,
    pub uri: String,
    pub albums: Vec<AlbumSummary>,
}

impl From<&crate::catalog::domain::ArtistView> for ArtistInfo {
    fn from(artist: &crate::catalog::domain::ArtistView) -> Self {
        Self {
            name: artist.name.clone(),
            uri: artist.id.clone(),
            image_url: artist.image.clone().unwrap_or_default(),
            tracks: artist.tracks.iter().map(Song::from).collect(),
        }
    }
}

impl ArtistInfo {
    pub fn into_domain(
        self,
        id: &str,
        albums: Vec<crate::catalog::domain::Album>,
    ) -> crate::catalog::domain::ArtistView {
        crate::catalog::domain::ArtistView {
            id: id.to_owned(),
            name: self.name,
            image: (!self.image_url.is_empty()).then_some(self.image_url),
            followers: 0,
            genres: Vec::new(),
            tracks: self.tracks.into_iter().map(Into::into).collect(),
            albums,
        }
    }
}

impl From<&crate::catalog::domain::Album> for AlbumSummary {
    fn from(album: &crate::catalog::domain::Album) -> Self {
        Self {
            id: album.id.clone(),
            name: album.name.clone(),
            year: album.year,
            cover: album.cover.clone().unwrap_or_default(),
            group: album.group.clone(),
        }
    }
}

impl AlbumSummary {
    pub fn into_domain(self) -> crate::catalog::domain::Album {
        crate::catalog::domain::Album {
            id: self.id,
            name: self.name,
            artists: Vec::new(),
            cover: (!self.cover.is_empty()).then_some(self.cover),
            year: self.year,
            group: self.group,
            tracks: Vec::new(),
        }
    }
}

impl From<&crate::library::domain::Follow> for Follow {
    fn from(follow: &crate::library::domain::Follow) -> Self {
        Self {
            id: follow.id.clone(),
            name: follow.name.clone(),
            image_url: follow.image.clone().unwrap_or_default(),
            kind: match follow.kind {
                crate::library::domain::FollowKind::Artist => "artist",
                crate::library::domain::FollowKind::User => "user",
                crate::library::domain::FollowKind::Channel => "channel",
            }
            .to_owned(),
        }
    }
}

impl From<Follow> for crate::library::domain::Follow {
    fn from(follow: Follow) -> Self {
        Self {
            id: follow.id,
            name: follow.name,
            image: (!follow.image_url.is_empty()).then_some(follow.image_url),
            kind: match follow.kind.as_str() {
                "user" => crate::library::domain::FollowKind::User,
                "channel" => crate::library::domain::FollowKind::Channel,
                _ => crate::library::domain::FollowKind::Artist,
            },
            source: Some(crate::catalog::domain::Source::Spotify),
        }
    }
}

impl From<&crate::catalog::domain::Song> for Song {
    fn from(song: &crate::catalog::domain::Song) -> Self {
        let spotify = song.source == crate::catalog::domain::Source::Spotify;
        let share = Share {
            id: song.id.clone(),
            url: if let Some(video) = song.video() {
                format!("https://www.youtube.com/watch?v={video}")
            } else if let Some(id) = song.id.strip_prefix("spotify:track:") {
                format!("https://open.spotify.com/track/{id}")
            } else {
                String::new()
            },
        };

        let album_id = song.album_id.clone().unwrap_or_default();
        let album = Album {
            url: if spotify {
                format!(
                    "spotify:album:{}",
                    crate::catalog::domain::id::bare(&album_id)
                )
            } else {
                String::new()
            },
            id: album_id,
            name: song.album.clone(),
            covers: song.cover.iter().cloned().collect(),
            year: song.album_year,
        };

        let artists = (0..song.artists.len().max(song.artist_ids.len()))
            .map(|index| Artist {
                id: song.artist_ids.get(index).cloned().unwrap_or_default(),
                name: song.artists.get(index).cloned().unwrap_or_default(),
                source: String::new(),
            })
            .collect();

        Self {
            id: song.id.clone(),
            url: song.uri.clone().unwrap_or_default(),
            name: song.name.clone(),
            duration: song.duration,
            share,
            album,
            artists,
            video_id: song
                .video_id
                .as_deref()
                .map(crate::catalog::domain::id::bare)
                .unwrap_or_default()
                .to_owned(),
            broken: song.broken,
        }
    }
}

impl From<Song> for crate::catalog::domain::Song {
    fn from(song: Song) -> Self {
        let album_id = if song.album.id.is_empty() {
            (!song.album.url.is_empty()).then(|| song.album.url.clone())
        } else {
            Some(song.album.id.clone())
        };

        Self {
            source: match crate::catalog::domain::id::platform(&song.id) {
                crate::catalog::domain::id::Platform::Spotify => {
                    crate::catalog::domain::Source::Spotify
                }
                crate::catalog::domain::id::Platform::YouTube => {
                    crate::catalog::domain::Source::YouTube
                }
                crate::catalog::domain::id::Platform::Local => {
                    crate::catalog::domain::Source::Local
                }
            },
            id: song.id.clone(),
            name: song.name,
            artists: song
                .artists
                .iter()
                .map(|artist| artist.name.clone())
                .collect(),
            artist_ids: song
                .artists
                .iter()
                .map(|artist| artist.id.clone())
                .collect(),
            album: song.album.name,
            album_id,
            album_year: song.album.year,
            playlist_id: None,
            cover: song.album.covers.first().cloned(),
            duration: song.duration,
            video_id: (!song.video_id.is_empty())
                .then(|| crate::catalog::domain::id::video(&song.video_id)),
            uri: (!song.url.is_empty()).then_some(song.url).or(Some(song.id)),
            broken: song.broken,
        }
    }
}

impl From<&crate::library::domain::Playlist> for Playlist {
    fn from(playlist: &crate::library::domain::Playlist) -> Self {
        Self {
            name: playlist.name.clone(),
            cover: playlist.cover.clone().unwrap_or_default(),
            owner: playlist.owner.clone().unwrap_or_default(),
            owner_id: playlist.owner_id.clone().unwrap_or_default(),
            track_count: playlist.track_count,
            songs: playlist.songs.iter().map(Song::from).collect(),
        }
    }
}

impl Playlist {
    /// Rebuilds the playlist a file holds. The id comes from the cache key and
    /// the mosaic from the songs, so the row paints what it painted before.
    pub fn into_domain(self, id: &str) -> crate::library::domain::Playlist {
        let songs: Vec<crate::catalog::domain::Song> =
            self.songs.into_iter().map(Into::into).collect();
        let source = match crate::catalog::domain::id::platform(id) {
            crate::catalog::domain::id::Platform::Spotify => {
                crate::catalog::domain::Source::Spotify
            }
            crate::catalog::domain::id::Platform::YouTube => {
                crate::catalog::domain::Source::YouTube
            }
            crate::catalog::domain::id::Platform::Local => crate::catalog::domain::Source::Local,
        };

        crate::library::domain::Playlist {
            id: id.to_owned(),
            name: self.name,
            subtitle: (!self.owner.is_empty()).then(|| self.owner.clone()),
            cover: (!self.cover.is_empty()).then_some(self.cover),
            covers: covers(&songs),
            source,
            owner: (!self.owner.is_empty()).then_some(self.owner),
            owner_id: (!self.owner_id.is_empty()).then_some(self.owner_id),
            track_count: if self.track_count > 0 {
                self.track_count
            } else {
                songs.len() as u32
            },
            songs,
            loading: false,
        }
    }
}

impl From<&crate::library::domain::Playlist> for Summary {
    fn from(playlist: &crate::library::domain::Playlist) -> Self {
        Self {
            id: playlist.id.clone(),
            name: playlist.name.clone(),
            cover: playlist.cover.clone().unwrap_or_default(),
            covers: playlist.covers.clone(),
            subtitle: playlist.subtitle.clone().unwrap_or_default(),
            owner: playlist.owner.clone().unwrap_or_default(),
        }
    }
}

impl Summary {
    pub fn into_domain(self) -> crate::library::domain::Playlist {
        crate::library::domain::Playlist {
            id: self.id,
            name: self.name,
            subtitle: (!self.subtitle.is_empty()).then_some(self.subtitle),
            cover: (!self.cover.is_empty()).then_some(self.cover),
            covers: self.covers,
            source: crate::catalog::domain::Source::Spotify,
            owner: (!self.owner.is_empty()).then_some(self.owner),
            owner_id: None,
            songs: Vec::new(),
            track_count: 0,
            loading: false,
        }
    }
}

#[cfg(test)]
#[path = "wire.test.rs"]
mod tests;
