use crate::catalog::domain::Song;
use serde::{Deserialize, Serialize};
fn zero(value: &u64) -> bool {
    *value == 0
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocalPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub songs: Vec<Song>,
    #[serde(default, skip_serializing_if = "zero")]
    pub modified: u64,
}

impl LocalPlaylist {
    pub fn covers(&self) -> Vec<String> {
        covers(&self.songs)
    }
}

pub(crate) fn covers(songs: &[Song]) -> Vec<String> {
    let mut covers = Vec::with_capacity(4);
    for cover in songs.iter().filter_map(|song| song.cover.as_deref()) {
        if covers.iter().any(|seen| seen == cover) {
            continue;
        }

        covers.push(cover.to_owned());
        if covers.len() == 4 {
            break;
        }
    }

    covers
}
