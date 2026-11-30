//! Every id in the app is `{platform}:{type}:{id}`.
//!
//! One place builds them and one place reads them, so a song, a playlist, an
//! artist and a channel answer the same question: which service, which kind of
//! thing, and which one. The functions here also read the shapes the app wrote
//! before the rule, so an old file, an old backup or an id pasted from another
//! app lands on the same name.

/// The service an id belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Spotify,
    YouTube,
    Local,
}

/// What an id names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Track,
    Playlist,
    Album,
    Artist,
    User,
    Channel,
    Collection,
    Radio,
    Room,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spotify => "spotify",
            Self::YouTube => "youtube",
            Self::Local => "local",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "spotify" => Some(Self::Spotify),
            "youtube" => Some(Self::YouTube),
            "local" => Some(Self::Local),
            _ => None,
        }
    }
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Track => "track",
            Self::Playlist => "playlist",
            Self::Album => "album",
            Self::Artist => "artist",
            Self::User => "user",
            Self::Channel => "channel",
            Self::Collection => "collection",
            Self::Radio => "radio",
            Self::Room => "room",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "track" => Some(Self::Track),
            "playlist" => Some(Self::Playlist),
            "album" => Some(Self::Album),
            "artist" => Some(Self::Artist),
            "user" => Some(Self::User),
            "channel" => Some(Self::Channel),
            "collection" => Some(Self::Collection),
            "radio" => Some(Self::Radio),
            "room" => Some(Self::Room),
            _ => None,
        }
    }
}

/// `{platform}:{type}:{id}`
pub fn make(platform: Platform, kind: Kind, id: &str) -> String {
    format!("{}:{}:{}", platform.as_str(), kind.as_str(), id)
}

/// The three parts of an id, when it carries all three.
pub fn parts(value: &str) -> Option<(Platform, Kind, &str)> {
    let (platform, rest) = value.split_once(':')?;
    let (kind, id) = rest.split_once(':')?;
    Some((Platform::parse(platform)?, Kind::parse(kind)?, id))
}

/// The platform an id belongs to. An id without one belongs to this app.
pub fn platform(value: &str) -> Platform {
    value
        .split_once(':')
        .and_then(|(name, _)| Platform::parse(name))
        .unwrap_or(Platform::Local)
}

/// The part the service understands, with the prefixes taken off.
pub fn bare(value: &str) -> &str {
    parts(value).map(|(_, _, id)| id).unwrap_or(value)
}

/// The id without its outer whitespace, or None when it is empty.
fn trimmed(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

/// Rebuilds an id from the first prefix it carries, with the platform and kind
/// that prefix names, or from the fallback when it carries none.
fn typed(value: &str, prefixes: &[(&str, Platform, Kind)], fallback: (Platform, Kind)) -> String {
    let Some(value) = trimmed(value) else {
        return String::new();
    };

    for (prefix, platform, kind) in prefixes {
        if let Some(id) = value.strip_prefix(prefix) {
            return make(*platform, *kind, id);
        }
    }

    make(fallback.0, fallback.1, value)
}

/// The id under the first prefix it carries, with the platform that prefix
/// names. The order matters: `youtube:track:` has to win over `youtube:`.
fn first<'a>(value: &'a str, prefixes: &[(&str, Platform)]) -> Option<(Platform, &'a str)> {
    prefixes
        .iter()
        .find_map(|(prefix, platform)| value.strip_prefix(prefix).map(|id| (*platform, id)))
}

/// The user a collection names, in either shape.
fn collection_user(value: &str) -> Option<&str> {
    value
        .strip_prefix("spotify:user:")
        .and_then(|rest| rest.strip_suffix(":collection"))
}

/// A song. A YouTube song is a video, and a local one belongs to this app.
pub fn track(value: &str) -> String {
    let Some(value) = trimmed(value) else {
        return String::new();
    };

    if let Some((platform, id)) = first(
        value,
        &[
            ("youtube:track:", Platform::YouTube),
            ("youtube:", Platform::YouTube),
            ("spotify:track:", Platform::Spotify),
            ("local:track:", Platform::Local),
            ("local:", Platform::Local),
        ],
    ) {
        return make(platform, Kind::Track, id);
    }

    // a bare id: its shape says which service it belongs to
    if super::link::youtube_video(value) {
        return make(Platform::YouTube, Kind::Track, value);
    }
    if super::link::spotify_id(value) {
        return make(Platform::Spotify, Kind::Track, value);
    }

    make(Platform::Local, Kind::Track, value)
}

/// A YouTube video, the thing a song plays. A video is always YouTube's, so
/// it never falls back to another platform the way a song id does.
pub fn video(value: &str) -> String {
    typed(
        value,
        &[("youtube:track:", Platform::YouTube, Kind::Track)],
        (Platform::YouTube, Kind::Track),
    )
}

/// A playlist. The liked songs of a user and a radio are playlists too, so
/// they keep the kind that names them.
pub fn playlist(value: &str) -> String {
    let Some(value) = trimmed(value) else {
        return String::new();
    };

    if let Some(user) = collection_user(value) {
        return make(Platform::Spotify, Kind::Collection, user);
    }
    if let Some(track) = value.strip_prefix("spotify:radio:track:") {
        return make(Platform::Spotify, Kind::Radio, track);
    }
    if let Some((platform, kind, id)) = parts(value)
        && matches!(kind, Kind::Collection | Kind::Radio)
    {
        return make(platform, kind, id);
    }
    if let Some((platform, id)) = first(
        value,
        &[
            ("youtube:playlist:", Platform::YouTube),
            ("spotify:playlist:", Platform::Spotify),
            ("local:playlist:", Platform::Local),
            ("local:", Platform::Local),
        ],
    ) {
        return make(platform, Kind::Playlist, id);
    }

    // a bare id: its shape says which service it belongs to
    if super::link::youtube_playlist(value) {
        return make(Platform::YouTube, Kind::Playlist, value);
    }
    if super::link::spotify_id(value) {
        return make(Platform::Spotify, Kind::Playlist, value);
    }

    make(Platform::Local, Kind::Playlist, value)
}

/// The spelling Spotify gives a liked-songs collection or a radio. The app
/// names both by kind internally, and a shared file or a frame carries the
/// provider's own URI, so these two are converted on the way out.
pub fn public_playlist(value: &str) -> String {
    if let Some(user) = value.strip_prefix("spotify:collection:") {
        return format!("spotify:user:{user}:collection");
    }

    if let Some(track) = value.strip_prefix("spotify:radio:") {
        return format!("spotify:radio:track:{track}");
    }

    value.to_owned()
}

/// An album.
pub fn album(value: &str) -> String {
    typed(
        value,
        &[("spotify:album:", Platform::Spotify, Kind::Album)],
        (Platform::Spotify, Kind::Album),
    )
}

/// An artist or a channel, whichever the platform names.
pub fn artist(value: &str) -> String {
    typed(
        value,
        &[
            ("spotify:artist:", Platform::Spotify, Kind::Artist),
            ("artist:", Platform::Spotify, Kind::Artist),
            ("youtube:channel:", Platform::YouTube, Kind::Channel),
            ("youtube:", Platform::YouTube, Kind::Channel),
        ],
        (Platform::Spotify, Kind::Artist),
    )
}

/// A user.
pub fn user(value: &str) -> String {
    let Some(value) = trimmed(value) else {
        return String::new();
    };

    if let Some(id) = value.strip_prefix("spotify:user:") {
        if let Some(user) = id.strip_suffix(":collection") {
            return make(Platform::Spotify, Kind::Collection, user);
        }
        return make(Platform::Spotify, Kind::User, id);
    }
    if let Some(id) = value.strip_prefix("user:") {
        return make(Platform::Spotify, Kind::User, id);
    }

    make(Platform::Spotify, Kind::User, value)
}

/// A channel.
pub fn channel(value: &str) -> String {
    typed(
        value,
        &[
            ("youtube:channel:", Platform::YouTube, Kind::Channel),
            ("youtube:", Platform::YouTube, Kind::Channel),
        ],
        (Platform::YouTube, Kind::Channel),
    )
}

/// A room, named by the relay it lives in and its code.
pub fn room(value: &str) -> String {
    typed(
        value,
        &[("local:room:", Platform::Local, Kind::Room)],
        (Platform::Local, Kind::Room),
    )
}

/// The 32-hex gid a Spotify provider id names, whatever shape it arrived in.
pub fn id_to_hex(id: &str) -> String {
    if id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return id.to_owned();
    }

    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut value: u128 = 0;
    for byte in id.bytes() {
        let Some(digit) = ALPHABET.iter().position(|entry| *entry == byte) else {
            return id.to_owned();
        };

        value = value.saturating_mul(62).saturating_add(digit as u128);
    }

    format!("{value:032x}")
}

/// The 22-char base62 id a 32-hex gid names.
pub fn hex_to_base62(hex: &str) -> String {
    let Ok(value) = u128::from_str_radix(hex, 16) else {
        return hex.to_owned();
    };

    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut encoded = Vec::new();
    let mut rest = value;
    if rest == 0 {
        encoded.push(b'0');
    } else {
        while rest > 0 {
            encoded.push(ALPHABET[(rest % 62) as usize]);
            rest /= 62;
        }
    }

    encoded.reverse();
    let text = String::from_utf8(encoded).unwrap_or_default();
    format!("{text:0>22}")
}

#[cfg(test)]
#[path = "id.test.rs"]
mod tests;
