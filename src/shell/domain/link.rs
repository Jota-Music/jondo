use crate::shell::domain::Route;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Playlist,
    Album,
    Artist,
    User,
    Channel,
    Song,
    Room,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Route(Route),
    Song(String),
    /// A room is an action, not a page: the line carries the code and its
    /// password, and joining is what reading it does.
    Room {
        code: String,
        password: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub kind: Kind,
    pub text: String,
    pub target: Target,
}
