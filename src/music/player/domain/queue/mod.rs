use std::collections::HashMap;

use rand::seq::SliceRandom;

use crate::shared::music::domain::Song;

fn seeded(seed: u64) -> impl FnMut() -> f64 {
    // Jota draws the shared order from this generator, so the same seed on
    // every member has to yield the same sequence. Mulberry32, stepped exactly
    // as the web client steps it.
    let mut state = seed as u32;
    move || {
        state = state.wrapping_add(0x6d2b79f5);
        let mut t = state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

fn permute(songs: &mut [Song], mut random: impl FnMut() -> f64) {
    for i in (1..songs.len()).rev() {
        let j = (random() * (i + 1) as f64) as usize;
        songs.swap(i, j);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    All,
    One,
}

impl Repeat {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Default)]
pub struct Queue {
    pub songs: Vec<Song>,
    pub at: usize,
    pub shuffle: bool,
    pub revision: u64,
}

impl Queue {
    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn set(&mut self, songs: Vec<Song>, start: usize) {
        self.songs = songs;
        self.at = start.min(self.songs.len().saturating_sub(1));
        self.rebuild();
    }

    // Replaces the queue with an order that is already authoritative, such as
    // one received from a room or restored from storage, so it must not be
    // reshuffled on arrival.
    pub fn replace(&mut self, songs: Vec<Song>, start: usize) {
        self.songs = songs;
        self.at = start.min(self.songs.len().saturating_sub(1));
        self.touch();
    }

    pub fn current(&self) -> Option<&Song> {
        self.songs.get(self.at)
    }

    /// Whether the queue holds exactly these songs, in any order. A source list
    /// matches a shuffled queue by membership, and duplicate ids are counted.
    pub fn same(&self, songs: &[Song]) -> bool {
        if self.songs.len() != songs.len() {
            return false;
        }

        let mut count: HashMap<&str, usize> = HashMap::with_capacity(self.songs.len());
        for song in &self.songs {
            *count.entry(song.id.as_str()).or_default() += 1;
        }

        for song in songs {
            let Some(left) = count.get_mut(song.id.as_str()) else {
                return false;
            };

            if *left == 0 {
                return false;
            }

            *left -= 1;
        }

        true
    }

    /// Replaces the track playing now without touching the rest of the queue,
    /// which is what a "play this" link does in Jota.
    pub fn replace_current(&mut self, song: Song) -> bool {
        let Some(current) = self.songs.get_mut(self.at) else {
            return false;
        };

        *current = song;
        self.touch();
        true
    }

    pub fn current_mut(&mut self) -> Option<&mut Song> {
        self.songs.get_mut(self.at)
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        self.rebuild();
    }

    pub fn set_shuffle(&mut self, on: bool, seed: Option<u64>) {
        self.shuffle = on;
        self.rebuild_with(seed);
    }

    pub fn flag_shuffle(&mut self, on: bool) {
        self.shuffle = on;
    }

    pub fn rebuild(&mut self) {
        self.rebuild_with(None);
    }

    // Shuffle permutes the songs themselves, the way Jota does, so the shared
    // queue carries the order every member plays instead of a private index map.
    fn rebuild_with(&mut self, seed: Option<u64>) {
        self.touch();
        if !self.shuffle || self.songs.is_empty() {
            return;
        }

        let anchor = self.current().map(|song| song.id.clone());
        match seed {
            Some(seed) => permute(&mut self.songs, seeded(seed)),
            None => self.songs.shuffle(&mut rand::rng()),
        }

        if let Some(anchor) = anchor
            && let Some(position) = self.songs.iter().position(|song| song.id == anchor)
        {
            self.at = position;
        }
    }

    // Inserts at an explicit position and keeps every copy of a song: the queue
    // is a play order, so the same track twice is two entries. A receiver must
    // end up with the sender's exact list.
    pub fn insert(&mut self, songs: Vec<Song>, at: usize) {
        if songs.is_empty() {
            return;
        }

        let empty = self.songs.is_empty();
        let at = at.min(self.songs.len());
        for (offset, song) in songs.into_iter().enumerate() {
            let index = at + offset;
            self.songs.insert(index, song);
            if !empty && index <= self.at {
                self.at += 1;
            }
        }

        self.touch();
    }

    pub fn update_video(&mut self, id: &str, video: &str) {
        if let Some(song) = self.songs.iter_mut().find(|song| song.id == id) {
            // The app keeps the composed form everywhere else, so a bare id
            // coming off the wire is completed here instead of stored as is.
            song.video_id = Some(crate::shared::music::domain::id::video(video));
            self.touch();
        }
    }

    pub fn next_index(&self, repeat: Repeat) -> Option<usize> {
        if self.songs.is_empty() {
            return None;
        }

        match repeat {
            Repeat::One => Some(self.at.min(self.songs.len() - 1)),
            Repeat::All => Some((self.at + 1) % self.songs.len()),
            Repeat::Off => (self.at + 1 < self.songs.len()).then_some(self.at + 1),
        }
    }

    pub fn previous_index(&self, repeat: Repeat) -> Option<usize> {
        if self.songs.is_empty() {
            return None;
        }

        match repeat {
            Repeat::One => Some(self.at.min(self.songs.len() - 1)),
            Repeat::All => Some(if self.at == 0 {
                self.songs.len() - 1
            } else {
                self.at - 1
            }),
            Repeat::Off => (self.at > 0).then(|| self.at - 1),
        }
    }

    /// The songs the queue would play next, in order. One never moves, and Off
    /// stops at the end instead of wrapping, so this matches `next_index`.
    pub fn ahead(&self, repeat: Repeat, count: usize) -> Vec<&Song> {
        let len = self.songs.len();
        if len == 0 || repeat == Repeat::One {
            return Vec::new();
        }

        let at = self.at.min(len - 1);
        let last = match repeat {
            Repeat::All => count.min(len - 1),
            _ => count.min(len - 1 - at),
        };

        (1..=last)
            .filter_map(|step| self.songs.get((at + step) % len))
            .collect()
    }

    pub fn move_song(&mut self, from: usize, to: usize) {
        if from >= self.songs.len() || to >= self.songs.len() || from == to {
            return;
        }

        let song = self.songs.remove(from);
        self.songs.insert(to, song);
        if self.at == from {
            self.at = to;
        } else if from < self.at && self.at <= to {
            self.at -= 1;
        } else if to <= self.at && self.at < from {
            self.at += 1;
        }

        self.touch();
    }

    pub fn move_after_current(&mut self, from: usize) {
        if from >= self.songs.len() || from == self.at || from == self.at + 1 {
            return;
        }

        let playing = self.songs.get(self.at).map(|song| song.id.clone());
        let song = self.songs.remove(from);
        let current = playing
            .and_then(|id| self.songs.iter().position(|song| song.id == id))
            .unwrap_or(0);
        self.songs.insert((current + 1).min(self.songs.len()), song);
        self.at = current;
        self.touch();
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.songs.len() {
            return;
        }

        self.songs.remove(index);
        if index < self.at {
            self.at -= 1;
        }

        if self.at >= self.songs.len() {
            self.at = self.songs.len().saturating_sub(1);
        }

        self.touch();
    }
}

/// Whether `next` reaches the room exactly as `prev` already did: the ids, the
/// order and the video of every row, which is all the wire carries. A revision
/// can move for reasons the wire never sees (a room video applied again, an
/// index jump), and re-sending the whole queue for one of those is pure noise.
pub fn shared(prev: &[Song], next: &[Song]) -> bool {
    prev.len() == next.len()
        && prev
            .iter()
            .zip(next)
            .all(|(before, after)| before.id == after.id && before.video() == after.video())
}

/// An incremental queue change a room can carry as a control message, so one
/// added song or one resolved video does not rewrite every member's queue.
pub enum Edit {
    Enqueue { songs: Vec<Song>, at: usize },
    Video { id: String, video: String },
}

/// The edit between two queues, or None when the change is structural and has
/// to travel as a full snapshot. Mirrors Jota's `delta`.
pub fn delta(prev: &[Song], next: &[Song]) -> Option<Edit> {
    if next.len() > prev.len() {
        let mut start = 0;
        while start < prev.len() && prev[start].id == next[start].id {
            start += 1;
        }

        let extra = next.len() - prev.len();
        for index in start..prev.len() {
            if prev[index].id != next[index + extra].id {
                return None;
            }
        }

        return Some(Edit::Enqueue {
            songs: next[start..start + extra].to_vec(),
            at: start,
        });
    }

    if next.len() != prev.len() {
        return None;
    }

    let mut changed = None;
    for index in 0..prev.len() {
        if prev[index].id != next[index].id {
            return None;
        }

        // The app stores the video id composed, the wire carries the bare one,
        // so the two forms are the same video and not a change.
        if prev[index].video() != next[index].video() {
            if changed.is_some() {
                return None;
            }

            changed = Some(index);
        }
    }

    let index = changed?;
    Some(Edit::Video {
        id: next[index].id.clone(),
        video: next[index].video()?.to_owned(),
    })
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
