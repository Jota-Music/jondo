mod location;
pub(crate) mod logs;
mod page;
#[cfg(target_os = "android")]
mod sources;
#[cfg(test)]
#[path = "backups.test.rs"]
mod tests;
mod widgets;

pub(crate) use logs::logs;
pub(crate) use page::backups;
#[cfg(target_os = "android")]
pub(super) use sources::sources;
