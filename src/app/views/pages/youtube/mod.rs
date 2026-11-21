mod actions;
mod editor;
mod page;
mod preview;
mod results;
#[cfg(test)]
#[path = "youtube.test.rs"]
mod tests;

pub use crate::app::Preview;
pub use crate::music::app::track::Editor;
pub use crate::music::domain::Mode;
pub use actions::{changed, parse_video, save, stripped, switch, video_of, wire};
pub use editor::show;
pub use page::{edit, open, tick};

pub(crate) use page::submit;
