pub(crate) mod about;
pub(crate) mod relay;
pub(crate) mod visuals;

mod panel;

pub(crate) use about::show as about;
#[cfg(target_os = "android")]
pub(crate) use panel::playback;
pub(crate) use panel::{discord, language, memory, wire};
pub(crate) use relay::show as relay;
pub(crate) use visuals::show as visuals;
