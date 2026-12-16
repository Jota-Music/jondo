use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::catalog::domain::{Filters as Choices, Song};
use crate::library::domain::{Follow, Playlist};
use crate::rooms::domain::Room;

use super::{LocalPlaylist, SyncStatus};

mod convert;
use super::store::{
    SpotifyAuth, enabled, full, full_volume, glow_default, interval, mote_default, on,
    sync_import_default, sync_interval_default, unset_glow, unset_mote, zero,
};

/// The shape `state.json` takes on disk. Every section holds what one part of
/// the app owns, so the file reads the way the app is built: the player, the
/// queue, the library, the sessions. A value left at its default is not
/// written, so a state file carries only what the user actually set.
///
/// Both conversions destructure their source, so a new field breaks the build
/// until it is placed here too.
#[derive(Serialize, Deserialize)]
pub(crate) struct Snapshot {
    #[serde(default)]
    version: u32,
    #[serde(default, skip_serializing_if = "zero")]
    player: Player,
    /// The queue moved to its own file in the cache folder. The section is read
    /// for the files written before the move and never written again.
    #[serde(default, skip_serializing)]
    queue: Queue,
    #[serde(default, skip_serializing_if = "zero")]
    library: Library,
    #[serde(default, skip_serializing_if = "zero")]
    follows: Follows,
    #[serde(default, skip_serializing_if = "zero")]
    saved: Saved,
    #[serde(default, skip_serializing_if = "zero")]
    graves: Graves,
    #[serde(default, skip_serializing_if = "zero")]
    settings: Settings,
    #[serde(default, skip_serializing_if = "zero")]
    filters: Filters,
    #[serde(default, skip_serializing_if = "zero")]
    spotify: Spotify,
    #[serde(default, skip_serializing_if = "zero")]
    youtube: Youtube,
    #[serde(default, skip_serializing_if = "zero")]
    sync: Sync,
    #[serde(default, skip_serializing_if = "zero")]
    relay: Relay,
    #[serde(default, skip_serializing_if = "zero")]
    rooms: Rooms,
}

/// What the player is doing: the sound, the place in the song and the mode the
/// queue plays in.
#[derive(PartialEq, Serialize, Deserialize)]
struct Player {
    #[serde(default = "full_volume", skip_serializing_if = "full")]
    volume: f32,
    #[serde(default, skip_serializing_if = "zero")]
    muted: bool,
    #[serde(default, skip_serializing_if = "zero")]
    position: f64,
    #[serde(default, skip_serializing_if = "zero")]
    shuffle: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    repeat: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_song: Option<Song>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            volume: full_volume(),
            muted: false,
            position: 0.0,
            shuffle: false,
            repeat: String::new(),
            last_song: None,
        }
    }
}

/// The songs waiting and the one playing.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Queue {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    songs: Vec<Song>,
    #[serde(default, skip_serializing_if = "zero")]
    index: usize,
}

/// The playlists the user made here and the order the shelf shows them in.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Library {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    playlists: Vec<LocalPlaylist>,
    #[serde(default, skip_serializing_if = "zero")]
    order: Order,
}

/// The shelf order and the time it last changed.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Order {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ids: Vec<String>,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Follows {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    items: Vec<Follow>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    at: BTreeMap<String, i64>,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Saved {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    items: Vec<Playlist>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    at: BTreeMap<String, i64>,
}

/// The ids removed locally, with the time of the removal, so a merge does not
/// bring them back from another device.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Graves {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    playlists: BTreeMap<String, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    follows: BTreeMap<String, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    saved: BTreeMap<String, i64>,
}

/// What the user set, apart from what a session holds.
#[derive(PartialEq, Serialize, Deserialize)]
struct Settings {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    locale: String,
    #[serde(default, skip_serializing_if = "zero")]
    discord: bool,
    #[serde(default, skip_serializing_if = "zero")]
    compact: bool,
    #[serde(default, skip_serializing_if = "zero")]
    always_on_top: bool,
    #[serde(default = "enabled", skip_serializing_if = "on")]
    backdrop: bool,
    #[serde(default = "glow_default", skip_serializing_if = "unset_glow")]
    glow: u8,
    #[serde(default = "mote_default", skip_serializing_if = "unset_mote")]
    mote: u8,
    #[serde(default = "sync_import_default", skip_serializing_if = "on")]
    trim_memory: bool,
    #[serde(default = "enabled", skip_serializing_if = "on")]
    pause_on_disconnect: bool,
    #[serde(default = "enabled", skip_serializing_if = "on")]
    pause_on_focus: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: String::new(),
            discord: false,
            compact: false,
            always_on_top: false,
            backdrop: enabled(),
            glow: glow_default(),
            mote: mote_default(),
            trim_memory: sync_import_default(),
            pause_on_disconnect: enabled(),
            pause_on_focus: enabled(),
        }
    }
}

/// The sources and orders the user picked, with the time they picked them, so a
/// backup merge can tell the newer choice from the older one.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Filters {
    #[serde(flatten)]
    choices: Choices,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Spotify {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auth: Option<SpotifyAuth>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    device: String,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Youtube {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    cookies: String,
    #[serde(default, skip_serializing_if = "zero")]
    full: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    browser: String,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
    /// The links the state carried before they moved to the cache with each
    /// song's pick. Read once at load and never written again.
    #[serde(default, skip_serializing)]
    links: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    picks: BTreeSet<String>,
}

#[derive(PartialEq, Serialize, Deserialize)]
struct Sync {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    folder: String,
    #[serde(default = "sync_import_default", skip_serializing_if = "on")]
    import: bool,
    #[serde(default = "sync_import_default", skip_serializing_if = "on")]
    auto: bool,
    #[serde(default = "sync_interval_default", skip_serializing_if = "interval")]
    interval: u64,
    #[serde(default, skip_serializing_if = "zero")]
    pending: bool,
    #[serde(default, skip_serializing_if = "zero")]
    status: SyncStatus,
    /// The pass this device holds for the sessions in the document.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pass: String,
}

impl Default for Sync {
    fn default() -> Self {
        Self {
            folder: String::new(),
            import: sync_import_default(),
            auto: sync_import_default(),
            interval: sync_interval_default(),
            pending: false,
            status: SyncStatus::default(),
            pass: String::new(),
        }
    }
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Relay {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    token: String,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Rooms {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    items: Vec<Room>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    order: Vec<String>,
    #[serde(default, skip_serializing_if = "zero")]
    at: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    password: String,
}

pub(super) fn version() -> u32 {
    2
}

/// The fields the first format kept flat, and the section each one belongs to.
/// A file written before the grouping is moved into its section, so both read
/// the same.
const GROUPS: [(&str, &[&str]); 3] = [
    (
        "player",
        &[
            "volume",
            "muted",
            "position",
            "shuffle",
            "repeat",
            "last_song",
        ],
    ),
    (
        "settings",
        &[
            "locale",
            "discord",
            "compact",
            "always_on_top",
            "backdrop",
            "trim_memory",
            "pause_on_disconnect",
            "pause_on_focus",
        ],
    ),
    ("library", &["playlists", "order"]),
];

fn group(value: &mut Value) {
    let Some(map) = value.as_object_mut() else {
        return;
    };

    let mut moved: Vec<(String, Map<String, Value>)> = Vec::new();

    for (name, keys) in GROUPS {
        let mut fields = Map::new();
        for key in keys {
            if let Some(value) = map.remove(*key) {
                fields.insert((*key).to_owned(), value);
            }
        }
        if !fields.is_empty() {
            moved.push((name.to_owned(), fields));
        }
    }

    // the queue was a bare array next to its index
    let mut queue = Map::new();
    if let Some(Value::Array(songs)) = map.remove("queue") {
        queue.insert("songs".to_owned(), Value::Array(songs));
    }
    if let Some(index) = map.remove("queue_index") {
        queue.insert("index".to_owned(), index);
    }
    if !queue.is_empty() {
        moved.push(("queue".to_owned(), queue));
    }

    for (name, fields) in moved {
        map.insert(name, Value::Object(fields));
    }
}

impl Snapshot {
    /// Reads the file. A file written before the sections were grouped holds
    /// the same values flat, so they are moved into their section first.
    pub(crate) fn from_text(text: &str) -> Result<Self, serde_json::Error> {
        // A file this version wrote reads straight into the sections, and the
        // library it carries is what the heap has to keep: building the whole
        // document first would cost every song twice.
        if let Ok(snapshot) = serde_json::from_str::<Self>(text)
            && snapshot.version >= version()
        {
            return Ok(snapshot);
        }

        let mut value: Value = serde_json::from_str(text)?;
        group(&mut value);
        serde_json::from_value(value)
    }

    /// The links the state carried before the cache owned them.
    pub(crate) fn links(&self) -> BTreeMap<String, String> {
        self.youtube.links.clone()
    }
}
