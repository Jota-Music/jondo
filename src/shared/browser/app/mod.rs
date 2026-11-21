#[cfg(all(any(unix, windows), not(target_os = "android")))]
mod desktop;

#[cfg(all(any(unix, windows), not(target_os = "android")))]
pub use desktop::{Jar, header, jars};

#[cfg(not(all(any(unix, windows), not(target_os = "android"))))]
mod unsupported;

#[cfg(not(all(any(unix, windows), not(target_os = "android"))))]
pub use unsupported::{Jar, header, jars};
