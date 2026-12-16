mod actions;
mod editor;
mod page;
mod preview;
mod results;
#[cfg(test)]
#[path = "youtube.test.rs"]
mod tests;

pub use crate::library::domain::Mode;
pub use crate::library::views::track::editor_state::Editor;
pub use crate::shell::Preview;
pub use actions::{changed, parse_video, save, stripped, switch, video_of, wire};
pub use editor::show;
pub use page::{edit, open, tick};

pub(crate) use page::submit;
