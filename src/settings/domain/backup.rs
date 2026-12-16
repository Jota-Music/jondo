#[derive(Debug, Default)]
pub struct Stats {
    pub bytes: usize,
    pub in_file: usize,
    pub hash: u32,
    pub playlists: usize,
    pub follows: usize,
    pub saved: usize,
    pub order: usize,
    pub settings: usize,
    pub sessions: usize,
    pub modified: bool,
}

impl Stats {
    pub fn changed(&self) -> usize {
        self.playlists + self.follows + self.saved + self.order + self.settings + self.sessions
    }
}
