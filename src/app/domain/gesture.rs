#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Order,
    SearchType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drag {
    Disc,
    Seek,
    Mini,
    Volume,
    Controls,
    Preview,
    PreviewVolume,
}

/// Moves `from` to where `to` was in an ordered list of ids. False when either
/// id is gone, so the caller leaves the stored order untouched.
pub(crate) fn move_id(ids: &mut Vec<String>, from: &str, to: &str) -> bool {
    let Some(from_index) = ids.iter().position(|id| id == from) else {
        return false;
    };

    let Some(to_index) = ids.iter().position(|id| id == to) else {
        return false;
    };

    let id = ids.remove(from_index);
    ids.insert(to_index, id);
    true
}

/// The list a reorder drag lifted a row out of, kept so the frame clock can
/// keep scrolling it while the pointer rests at an edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reorder {
    Queue,
    Playlist(String),
}
