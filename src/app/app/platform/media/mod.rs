#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;

mod session;

#[cfg(target_os = "android")]
pub use session::install;
#[cfg(not(target_os = "android"))]
pub use session::install;
pub use session::sync;
