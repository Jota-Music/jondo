mod clock;
mod events;
mod jobs;
mod models;
pub mod platform;
mod preview;
mod route;
mod store;

pub mod catalog;
pub mod clipboard;
pub mod library;
pub mod pages;
pub mod player;
pub mod rooms;
pub mod settings;

#[cfg(test)]
#[path = "app.test.rs"]
mod tests;

pub use self::pages::Pages;
pub use crate::app::domain::{Choice, Drag, Reorder};
pub use crate::app::domain::{History, Route};
pub use crate::app::domain::{SearchState, Toast};
pub use crate::music::app::{Cache, Table};
pub use crate::music::domain::{Filter, Order, SearchType};
pub use crate::settings::app::SpotifyState;
pub use crate::shared::platform::pin::pinnable;
pub use jobs::{Event, Jobs};
pub use models::Models;
#[cfg(target_os = "android")]
pub use models::PendingSaf;
pub(crate) use models::chosen_source;
pub use preview::Preview;

pub(crate) use crate::shared::storage::library as cache;
