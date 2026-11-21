mod api;
mod catalog;
mod library;
mod login;
mod message;
mod playlist;
mod radio;
mod session;
#[cfg(test)]
#[path = "spotify.test.rs"]
mod tests;
mod tracks;

pub(crate) use api::api_uri;
pub use api::{CLIENT_ID, device};
pub use catalog::{album, artist, cached_album, cached_artist, search};
pub use library::{cached_user, following, friends, library, liked, user};
pub use login::{Login, login};
pub use message::enrich_albums;
pub use playlist::playlist;
pub use radio::radio;

pub use session::Session;
