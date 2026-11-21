use serde::{Deserialize, Serialize};

use super::Source;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FollowKind {
    #[default]
    Artist,
    User,
    Channel,
}

/// One follow, stored under the key Jota writes into its backup: `artist:<id>`,
/// `youtube:<channel>` and a bare handle for a Spotify user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Follow {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "is_artist")]
    pub kind: FollowKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
}

fn is_artist(kind: &FollowKind) -> bool {
    *kind == FollowKind::Artist
}

impl Follow {
    pub fn key(kind: FollowKind, id: &str) -> String {
        match kind {
            // The app keeps Spotify provider ids as the 32-hex gids, so a
            // follow read from Jota's base62 form lands on the same entry as
            // the one this app adds from its own catalog.
            FollowKind::Artist => {
                let bare = super::id::bare(id);
                let hex =
                    if bare.len() == 22 && bare.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                        super::id::id_to_hex(bare)
                    } else {
                        bare.to_owned()
                    };
                super::id::artist(&hex)
            }
            FollowKind::Channel => super::id::channel(id),
            FollowKind::User => super::id::user(id),
        }
    }

    /// The id the source service understands, without the follow key prefix.
    pub fn target(&self) -> &str {
        super::id::bare(&self.id)
    }

    pub fn spotify(kind: FollowKind, id: &str, name: &str, image: Option<String>) -> Self {
        Self {
            id: Self::key(kind, id),
            name: name.to_owned(),
            image,
            kind,
            source: Some(Source::Spotify),
        }
    }

    pub fn youtube(id: &str, name: &str, image: Option<String>) -> Self {
        Self {
            id: Self::key(FollowKind::Channel, id),
            name: name.to_owned(),
            image,
            kind: FollowKind::Channel,
            source: Some(Source::YouTube),
        }
    }

    /// Reads a key from either app's store or backup and normalizes it to one
    /// of the three forms this app routes on.
    pub fn canonical(value: &str) -> Self {
        let value = value.trim();
        if value.is_empty() {
            return Self::default();
        }

        // the shape this app writes now
        if let Some((_, kind, id)) = super::id::parts(value) {
            match kind {
                super::id::Kind::Artist => {
                    return Self::spotify(FollowKind::Artist, id, id, None);
                }
                super::id::Kind::User => return Self::spotify(FollowKind::User, id, id, None),
                super::id::Kind::Channel => return Self::youtube(id, id, None),
                _ => {}
            }
        }

        // the shapes this app wrote before the rule
        if let Some(id) = value
            .strip_prefix("artist:")
            .or_else(|| value.strip_prefix("spotify:artist:"))
        {
            return Self::spotify(FollowKind::Artist, id, id, None);
        }

        if let Some(id) = value
            .strip_prefix("user:")
            .or_else(|| value.strip_prefix("spotify:user:"))
        {
            return Self::spotify(FollowKind::User, id, id, None);
        }

        if let Some(id) = value.strip_prefix("youtube:") {
            return Self::youtube(id, id, None);
        }

        // A bare base62 id is an artist Jondo wrote before follows carried a
        // prefix; Jota only stores users bare.
        if value.len() == 22 && value.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Self::spotify(FollowKind::Artist, value, value, None);
        }

        Self::spotify(FollowKind::User, value, value, None)
    }
}

#[cfg(test)]
#[path = "follow.test.rs"]
mod tests;
