use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use crate::catalog::domain::Song;
use crate::rooms::domain::Room;

use crate::settings::views::storage::format::*;
use crate::shared::kernel::app::clock::now_ms;

use super::file::*;
use super::links;
use super::queue;

/// The closing path writes on the UI thread while the writer thread may be
/// writing the same temporary file, and whichever renames second loses the
/// race. The lock is only held while a file is being written, so the frame
/// never waits for a disk flush it did not ask for.
static WRITING: Mutex<()> = Mutex::new(());

/// Moves an unreadable file aside so the next save does not replace it with
/// the defaults, and says where it went.
fn aside(path: &Path, error: &dyn std::fmt::Display) {
    let kept = path.with_extension("bad");
    match fs::rename(path, &kept) {
        Ok(()) => log::warn!(
            "cannot read {}: {error}; kept as {}",
            path.display(),
            kept.display()
        ),
        Err(failure) => log::warn!(
            "cannot read {}: {error}; cannot keep it: {failure}",
            path.display()
        ),
    }
}

impl Store {
    pub fn load() -> Self {
        crate::settings::views::storage::cache::start();
        match path() {
            Some(path) => Self::load_from(&path),
            None => Self::default(),
        }
    }

    /// An unreadable store is moved aside instead of being replaced by the
    /// defaults the next save writes on top, so one bad byte never costs the
    /// queue, the local playlists or the session.
    pub(super) fn load_from(path: &Path) -> Self {
        // A file that cannot be read at all is kept aside the same way a file
        // that cannot be parsed is: starting from the defaults and saving over
        // it would replace the library with an empty one.
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Self::default();
            }
            Err(error) => {
                aside(path, &error);
                return Self::default();
            }
        };

        match Snapshot::from_text(&text) {
            Ok(snapshot) => {
                // the picks left the state for the cache, one file per song. A
                // file written before the move still carries them, so they move
                // over and the next save drops them from the state.
                let picks = snapshot.links();
                let mut store = Self::from(snapshot);
                store.normalize();
                links::migrate(picks);

                // the queue left the state file for the cache folder. A file
                // written before the move still carries it, so it moves over.
                match queue::load(path) {
                    Some((songs, index)) => {
                        store.queue = songs;
                        store.queue_index = index;
                    }
                    None if !store.queue.is_empty() => {
                        queue::save(path, &store.queue, store.queue_index);
                    }
                    None => {}
                }

                store
            }
            Err(error) => {
                aside(path, &error);
                Self::default()
            }
        }
    }

    /// Brings the ids the file holds to the names the app writes now, and the
    /// local follow list to the key format Jota stores, so a follow written by
    /// either app reads the same here.
    pub(super) fn normalize(&mut self) {
        for song in self.queue.iter_mut() {
            song.normalize();
        }

        for playlist in self.playlists.iter_mut() {
            playlist.id = crate::catalog::domain::id::playlist(&playlist.id);
            // Modified used to be whole seconds, and a build in between scaled
            // it again: bring either shape to millis so a merge compares real
            // clocks.
            if playlist.modified > 0 && playlist.modified < 10_000_000_000 {
                playlist.modified *= 1000;
            } else if playlist.modified > 100_000_000_000_000 {
                playlist.modified /= 1000;
            }

            for song in playlist.songs.iter_mut() {
                song.normalize();
            }
        }

        for playlist in self.saved.iter_mut() {
            playlist.normalize();
        }

        for id in self.order.iter_mut() {
            *id = crate::catalog::domain::id::playlist(id);
        }

        for id in self.room_order.iter_mut() {
            *id = crate::catalog::domain::id::room(id);
        }

        for room in self.rooms.iter_mut() {
            room.id = crate::catalog::domain::id::room(&room.id);
        }

        for (id, at) in std::mem::take(&mut self.playlist_graves) {
            self.playlist_graves
                .insert(crate::catalog::domain::id::playlist(&id), at);
        }

        for (id, at) in std::mem::take(&mut self.saved_graves) {
            self.saved_graves
                .insert(crate::catalog::domain::id::playlist(&id), at);
        }

        if self.follows.is_empty() {
            return;
        }

        let mut times = std::mem::take(&mut self.follows_at);
        let mut follows = Vec::with_capacity(self.follows.len());
        for mut follow in std::mem::take(&mut self.follows) {
            let old = follow.id.clone();
            let target = follow.target().to_owned();
            if target.is_empty() {
                continue;
            }

            follow.id = crate::library::domain::Follow::key(follow.kind, &target);
            if follow.name.is_empty() || follow.name == old {
                follow.name = target;
            }

            if follow.source.is_none() {
                follow.source = Some(match follow.kind {
                    crate::library::domain::FollowKind::Channel => {
                        crate::catalog::domain::Source::YouTube
                    }
                    _ => crate::catalog::domain::Source::Spotify,
                });
            }

            if let Some(at) = times.remove(&old) {
                self.follows_at.insert(follow.id.clone(), at);
            }

            follows.push(follow);
        }

        self.follows = follows;
        self.follows_at.extend(times);
        let graves = std::mem::take(&mut self.follow_graves);
        for (id, at) in graves {
            let key = crate::library::domain::Follow::canonical(&id).id;
            let entry = self.follow_graves.entry(key).or_default();
            if at > *entry {
                *entry = at;
            }
        }
    }

    pub fn link(&mut self, id: &str, video: &str) -> bool {
        self.set_link(id, video, false)
    }

    pub fn pick(&mut self, id: &str, video: &str) -> bool {
        self.set_link(id, video, true)
    }

    pub(super) fn set_link(&mut self, id: &str, video: &str, manual: bool) -> bool {
        if id.is_empty() {
            return false;
        }

        let video = crate::catalog::domain::id::video(video);

        if video.is_empty() {
            let pinned = self.youtube_picks.remove(id);
            let picked = links::read(id).is_some();
            links::forget(id);
            return pinned || picked;
        }

        if crate::catalog::domain::id::video(id) == video {
            return false;
        }

        if !manual && self.youtube_picks.contains(id) {
            return false;
        }

        let mut changed = false;
        if links::read(id).as_deref() != Some(video.as_str()) {
            links::write(id, &video);
            changed = true;
        }

        if manual && self.youtube_picks.insert(id.to_owned()) {
            changed = true;
        }

        changed
    }

    /// Hands the state to the writer thread, which keeps only the newest copy
    /// waiting. A frame never waits for a disk flush.
    pub fn save(&self) {
        let slot = writer();
        let mut waiting = slot.store.lock().unwrap_or_else(PoisonError::into_inner);
        *waiting = Some(self.clone());
        slot.ready.notify_one();
    }

    /// Writes now, for the paths that end the process.
    pub fn save_now(&self) {
        self.clone().write();
    }

    pub(super) fn write(self) {
        let Some(path) = path() else {
            return;
        };

        self.write_to(&path);
    }

    pub(super) fn write_to(self, path: &Path) {
        // The closing path writes on the UI thread while the writer thread may
        // still hold an earlier snapshot, so both files take the lock: the
        // queue is a temporary write and a rename of its own, and two of those
        // over the same name leave one mixed file behind.
        let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);

        // the queue is the big one and it lives in the cache folder, so the
        // state file is written without it
        queue::save(path, &self.queue, self.queue_index);

        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            log::warn!("cannot create {}: {error}", parent.display());
            return;
        }

        let temp = crate::settings::views::storage::cache::scratch(path);
        let write = || -> std::io::Result<()> {
            let file = fs::File::create(&temp)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o600))?;
            }

            let mut writer = std::io::BufWriter::new(file);
            serde_json::to_writer(&mut writer, &Snapshot::from(self))
                .map_err(std::io::Error::other)?;
            writer.flush()?;
            writer.get_ref().sync_all()?;
            fs::rename(&temp, path)
        };

        if let Err(error) = write() {
            let _ = fs::remove_file(&temp);
            log::warn!("cannot save {}: {error}", path.display());
        }
    }

    pub fn playlist(&self, id: &str) -> Option<&LocalPlaylist> {
        self.playlists.iter().find(|playlist| playlist.id == id)
    }

    pub fn playlist_mut(&mut self, id: &str) -> Option<&mut LocalPlaylist> {
        self.playlists.iter_mut().find(|playlist| playlist.id == id)
    }

    pub fn create_playlist(&mut self, name: &str) -> String {
        let id = crate::catalog::domain::local_playlist_id();
        self.playlists.insert(
            0,
            LocalPlaylist {
                id: id.clone(),
                name: name.to_owned(),
                songs: Vec::new(),
                modified: now_ms() as u64,
            },
        );
        id
    }

    pub fn delete_playlist(&mut self, id: &str) {
        self.playlists.retain(|playlist| playlist.id != id);
        self.playlist_graves.insert(id.to_owned(), now_ms());
    }

    pub fn add_song(&mut self, playlist_id: &str, song: Song) -> bool {
        let Some(playlist) = self.playlist_mut(playlist_id) else {
            return false;
        };

        if playlist.songs.iter().any(|existing| existing.id == song.id) {
            return false;
        }

        playlist.songs.push(song);
        playlist.modified = now_ms() as u64;
        true
    }

    pub fn save_room(&mut self, room: Room) {
        crate::rooms::app::saved::save_room(&mut self.rooms, room);
    }
    pub fn remove_room(&mut self, id: &str) {
        crate::rooms::app::saved::remove_room(&mut self.rooms, &mut self.room_order, id);
    }
    pub fn rooms_ordered(&self) -> Vec<Room> {
        crate::rooms::app::saved::rooms_ordered(&self.rooms, &self.room_order)
    }
}
