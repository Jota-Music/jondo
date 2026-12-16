mod clock;
mod events;
mod jobs;
mod models;
pub mod platform;
mod preview;
mod route;
mod store;

pub mod clipboard;
pub mod pages;

#[cfg(test)]
#[path = "app.test.rs"]
mod tests;

pub use self::pages::Pages;
pub use crate::catalog::domain::{Filter, Order, SearchType};
pub use crate::library::views::table::{Cache, Table};
pub use crate::settings::app::SpotifyState;
pub use crate::shared::platform::pin::pinnable;
pub use crate::shell::domain::{Choice, Drag, Reorder};
pub use crate::shell::domain::{History, Route};
pub use crate::shell::domain::{SearchState, Toast};
pub use jobs::{Event, Jobs};
pub use models::Models;
#[cfg(target_os = "android")]
pub use models::PendingSaf;

pub use preview::Preview;

pub(crate) use crate::settings::views::storage::library as cache;
