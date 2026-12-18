pub(crate) mod follow;
pub(crate) mod saved;

use crate::catalog::domain::Song;

pub(crate) fn playlist_name(name: &str) -> Option<&str> {
    let name = name.trim();
    (!name.is_empty()).then_some(name)
}

pub(crate) fn reorder_song(songs: &mut Vec<Song>, from: usize, to: usize) -> bool {
    if from == to || from >= songs.len() || to >= songs.len() {
        return false;
    }
    let song = songs.remove(from);
    songs.insert(to, song);
    true
}
