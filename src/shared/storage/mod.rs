use std::path::PathBuf;
use std::sync::OnceLock;
static HOME: OnceLock<PathBuf> = OnceLock::new();

/// Pins the folder the app writes to. Called once, before anything reads the
/// store: a test hands it a temporary folder so a run never touches the real
/// state, and `JONDO_HOME` gives the same thing to a portable install.
pub fn use_home(dir: impl Into<PathBuf>) {
    let _ = HOME.set(dir.into());
}

pub fn use_home_from_env() {
    if let Some(dir) = std::env::var_os("JONDO_HOME").filter(|value| !value.is_empty()) {
        use_home(dir);
    }
}

pub fn dir() -> Option<PathBuf> {
    if let Some(home) = HOME.get() {
        return Some(home.clone());
    }

    platform_dir()
}

fn platform_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        crate::shared::platform::android::data_dir()
    }

    #[cfg(not(target_os = "android"))]
    {
        directories::ProjectDirs::from("", "", "jondo").map(|dirs| dirs.config_dir().to_path_buf())
    }
}

pub fn path() -> Option<PathBuf> {
    dir().map(|dir| dir.join("state.json"))
}
