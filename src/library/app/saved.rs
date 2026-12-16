use crate::library::domain::Playlist;
use std::collections::BTreeMap;

pub(crate) enum Change {
    Local,
    Added,
    Removed,
}

pub(crate) fn toggle(
    saved: &mut Vec<Playlist>,
    saved_at: &mut BTreeMap<String, i64>,
    saved_graves: &mut BTreeMap<String, i64>,
    playlist: &Playlist,
) -> Change {
    if playlist.is_local() {
        return Change::Local;
    }

    if let Some(position) = saved.iter().position(|item| item.id == playlist.id) {
        saved.remove(position);
        saved_at.remove(&playlist.id);
        saved_graves.insert(
            playlist.id.clone(),
            crate::shared::kernel::app::clock::now_ms(),
        );
        Change::Removed
    } else {
        let mut summary = playlist.clone();
        summary.songs.clear();
        summary.loading = false;
        saved_at.insert(
            playlist.id.clone(),
            crate::shared::kernel::app::clock::now_ms(),
        );
        saved.push(summary);
        Change::Added
    }
}

pub(crate) fn refresh(playlists: &mut [Playlist], playlist: &Playlist) -> bool {
    let Some(saved) = playlists.iter_mut().find(|item| item.id == playlist.id) else {
        return false;
    };

    saved.name = playlist.name.clone();
    saved.subtitle = playlist.subtitle.clone();
    saved.cover = playlist.cover.clone();
    saved.covers = playlist.covers.clone();
    saved.owner = playlist.owner.clone();
    saved.track_count = playlist.track_count;
    saved.source = playlist.source;
    true
}
