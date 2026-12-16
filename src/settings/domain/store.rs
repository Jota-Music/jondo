use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::domain::{Filters, Song};
use crate::library::domain::{LocalPlaylist, Playlist};
use crate::rooms::domain::Room;

use crate::settings::domain::SyncStatus;
pub(crate) use crate::settings::domain::report::zero;

/// The session Jota stores: the account and the reusable credentials the
/// accesspoint hands back at login. Jondo keeps the same pair, so either app can
/// carry the other's session through the backup.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpotifyAuth {
    /// Declared before `username` so the JSON is byte-identical to Jota's, which
    /// marshals a map and therefore sorts the keys. Two apps sharing one backup
    /// would otherwise re-encrypt each other's session on every pass.
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub username: String,
}

impl SpotifyAuth {
    pub fn signed_in(&self) -> bool {
        !self.username.is_empty() && !self.data.is_empty()
    }
}

pub(crate) fn full_volume() -> f32 {
    1.0
}

/// True when a field holds the value it would get without being written, so a
/// state file carries only what the user actually set.
pub(crate) fn full(value: &f32) -> bool {
    *value == full_volume()
}

pub(crate) fn on(value: &bool) -> bool {
    *value
}

pub(crate) fn interval(value: &u64) -> bool {
    *value == sync_interval_default()
}

/// How strongly the ambient glow reads, as a percentage: the number the
/// settings field shows, so the store and the panel never disagree.
pub const GLOW: u8 = 12;

/// The range each glow knob accepts, as the percentage its field shows. The
/// steppers, the field and the setter read it from here, so a typed value, a
/// step and a reset all land on the same bounds.
pub const GLOW_RANGE: (u8, u8) = (5, 50);

/// The dust's size, as a percentage of the radius the field paints.
pub const MOTE: u8 = 100;

pub const MOTE_RANGE: (u8, u8) = (40, 250);

pub(crate) fn glow_default() -> u8 {
    GLOW
}

pub(crate) fn mote_default() -> u8 {
    MOTE
}

pub(crate) fn unset_glow(value: &u8) -> bool {
    *value == glow_default()
}

pub(crate) fn unset_mote(value: &u8) -> bool {
    *value == mote_default()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Store {
    pub playlists: Vec<LocalPlaylist>,
    pub volume: f32,
    pub muted: bool,
    pub last_song: Option<Song>,
    pub queue: Vec<Song>,
    pub queue_index: usize,
    pub position: f64,
    pub spotify: Option<SpotifyAuth>,
    pub spotify_device: String,
    pub shuffle: bool,
    pub repeat: String,
    pub compact: bool,
    pub always_on_top: bool,
    /// The ambient glow behind the content. On unless it was turned off: the
    /// app looks like this out of the box, so a fresh install needs no setup.
    pub backdrop: bool,
    /// How strongly the glow reads and how big its dust is, as percentages:
    /// both depend on the screen they are seen on, so they are knobs.
    pub glow: u8,
    pub mote: u8,
    pub order: Vec<String>,
    pub follows: Vec<crate::library::domain::Follow>,
    pub saved: Vec<Playlist>,
    pub relay_url: String,
    pub relay_token: String,
    pub rooms: Vec<Room>,
    pub room_order: Vec<String>,
    pub room_code: String,
    pub room_password: String,
    pub sync_folder: String,
    pub sync_import: bool,
    pub sync_auto: bool,
    pub sync_interval: u64,
    pub sync_pending: bool,
    pub sync_status: SyncStatus,
    pub order_at: i64,
    pub room_at: i64,
    pub relay_at: i64,
    pub playlist_graves: BTreeMap<String, i64>,
    pub follow_graves: BTreeMap<String, i64>,
    pub saved_graves: BTreeMap<String, i64>,
    pub follows_at: BTreeMap<String, i64>,
    pub locale: String,
    pub discord: bool,
    pub youtube_cookies: String,
    pub youtube_full: bool,
    /// The browser the session was imported from, so a launch can read it again
    /// instead of asking which one to use every time.
    pub youtube_browser: String,
    pub youtube_at: i64,
    pub spotify_at: i64,
    pub session_pass: String,
    pub trim_memory: bool,
    pub pause_on_disconnect: bool,
    pub pause_on_focus: bool,
    /// The source each shelf shows and the order each list keeps, so a choice
    /// the user made is still there on the next launch.
    pub filters: Filters,
    /// When the filters above were chosen, so a backup merge knows which device
    /// picked last.
    pub filters_at: i64,
    pub saved_at: BTreeMap<String, i64>,
    pub youtube_picks: BTreeSet<String>,
}

pub(crate) fn sync_import_default() -> bool {
    true
}

pub(crate) fn enabled() -> bool {
    true
}

pub(crate) fn sync_interval_default() -> u64 {
    15
}

impl Default for Store {
    fn default() -> Self {
        Self {
            playlists: Vec::new(),
            volume: 1.0,
            muted: false,
            last_song: None,
            queue: Vec::new(),
            queue_index: 0,
            position: 0.0,
            spotify: None,
            spotify_device: String::new(),
            shuffle: false,
            repeat: String::new(),
            compact: false,
            always_on_top: false,
            backdrop: true,
            glow: GLOW,
            mote: MOTE,
            order: Vec::new(),
            follows: Vec::new(),
            saved: Vec::new(),
            relay_url: String::new(),
            relay_token: String::new(),
            rooms: Vec::new(),
            room_order: Vec::new(),
            room_code: String::new(),
            room_password: String::new(),
            sync_folder: String::new(),
            sync_import: true,
            sync_auto: true,
            sync_interval: 15,
            sync_pending: false,
            sync_status: SyncStatus::default(),
            order_at: 0,
            room_at: 0,
            relay_at: 0,
            playlist_graves: BTreeMap::new(),
            follow_graves: BTreeMap::new(),
            saved_graves: BTreeMap::new(),
            follows_at: BTreeMap::new(),
            saved_at: BTreeMap::new(),
            youtube_picks: BTreeSet::new(),
            locale: String::new(),
            discord: false,
            youtube_cookies: String::new(),
            youtube_full: false,
            youtube_browser: String::new(),
            youtube_at: 0,
            spotify_at: 0,
            session_pass: String::new(),
            trim_memory: true,
            pause_on_disconnect: true,
            pause_on_focus: true,
            filters: Filters::default(),
            filters_at: 0,
        }
    }
}
