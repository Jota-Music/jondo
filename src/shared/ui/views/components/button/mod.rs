//! Every button the app shares, one file per variant: a new shape is a new
//! file beside its siblings instead of another arm in one growing module.

mod base;
mod circle;
mod dismiss;
mod heart;
mod icon;
mod reload;
mod spinner;
mod tile;

pub use circle::{circle, circle_in, circle_spinner};
pub use dismiss::{dismiss, dismiss_in};
pub use heart::heart;
pub use icon::{icon_flat, icon_flat_in, icon_named, icon_named_in};
pub use reload::reload;
pub use spinner::spinner;
pub use tile::tile;

#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
