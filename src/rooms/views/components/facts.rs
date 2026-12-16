use crate::catalog::domain::Song;
use crate::rooms::domain::{self as rooms, Room, RoomStatus};
use crate::rooms::views::adapters::Rooms;

use super::ACTIVE_ROOM;

/// What a room card paints, read once from the room, the relay cache and what
/// the player is sounding.
pub(crate) struct Facts {
    pub ephemeral: bool,
    pub mine: bool,
    pub live: bool,
    pub connecting: bool,
    pub peers: usize,
    pub status: RoomStatus,
    pub known: bool,
    pub pending: bool,
    pub needs_password: bool,
    pub cover_url: Option<String>,
    pub song_name: Option<String>,
    pub artist: Option<String>,
    pub name: String,
}

pub(crate) fn facts(rooms: &Rooms, playing: Option<&Song>, room: &Room) -> Facts {
    let ephemeral = room.id == ACTIVE_ROOM;
    let mine = ephemeral || room.id == rooms::room_id(&rooms.relay, &rooms.code);
    let live = mine && rooms.live();
    let connecting = mine && rooms.connecting();
    let peers = rooms.peers;
    let status = rooms.statuses.get(&room.id).cloned().unwrap_or_default();
    let known = rooms.statuses.contains_key(&room.id);
    let pending = rooms.pending_statuses.contains(&room.id);
    let needs_password = status.locked && room.password.is_empty();

    // The room we are in already knows what it plays, so its tile paints that
    // instead of waiting for the next relay poll; every other room reads the
    // relay's cached playback.
    let local = live
        .then(|| {
            playing.map(|song| {
                (
                    song.cover.clone(),
                    song.name.clone(),
                    song.artists
                        .first()
                        .cloned()
                        .filter(|name| !name.is_empty()),
                )
            })
        })
        .flatten();
    let cached = status
        .active
        .then_some(status.state.as_ref())
        .flatten()
        .and_then(|playback| playback.song.as_ref());
    let (cover_url, song_name, artist) = match local {
        Some((cover, name, artist)) => (cover, Some(name), artist),
        None => (
            cached.and_then(|song| song.album.covers.first().cloned()),
            cached.map(|song| song.name.clone()),
            cached
                .and_then(|song| song.artists.first())
                .map(|artist| artist.name.clone())
                .filter(|name| !name.is_empty()),
        ),
    };

    let name = if room.name.is_empty() {
        room.code.clone()
    } else {
        room.name.clone()
    };

    Facts {
        ephemeral,
        mine,
        live,
        connecting,
        peers,
        status,
        known,
        pending,
        needs_password,
        cover_url,
        song_name,
        artist,
        name,
    }
}

/// What the room is playing, on the single line the shelf gives a tile: the
/// same strip a playlist card fills with its owner and count.
pub(crate) fn subtitle(facts: &Facts) -> Option<String> {
    match (facts.song_name.clone(), facts.artist.clone()) {
        (Some(song), Some(artist)) => Some(format!("{song} · {artist}")),
        (Some(song), None) => Some(song),
        (None, artist) => artist,
    }
}
