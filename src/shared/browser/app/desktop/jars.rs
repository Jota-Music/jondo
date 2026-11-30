//! Finds the cookie jars a desktop browser keeps.
//!
//! Chromium keeps its cookie values encrypted — under a keyring password on
//! Linux and macOS, under DPAPI on Windows — while Firefox keeps them in the
//! clear. Both jars are copied before reading, because the browser keeps the
//! live file locked and what is still in the write-ahead log would otherwise be
//! missed. Android cannot reach a browser jar: the phone version accepts pasted
//! cookies instead.

use std::path::PathBuf;

/// Where a browser keeps its profiles. The same browser uses a different folder
/// on each desktop, and on Windows even a different root per browser.
pub(super) enum Base {
    /// The per-user configuration: `~/.config`, `~/Library/Application Support`
    /// or `%APPDATA%`.
    Config,
    /// The per-user local data: `%LOCALAPPDATA%` on Windows, the configuration
    /// folder everywhere else. Only the Windows roots use it.
    #[cfg_attr(not(windows), allow(dead_code))]
    Local,
    /// Straight from the home directory, where the Linux and macOS browsers keep
    /// their profiles.
    #[cfg_attr(windows, allow(dead_code))]
    Home,
}

pub(super) struct Root {
    pub(super) name: &'static str,
    pub(super) path: &'static str,
    pub(super) base: Base,
    pub(super) firefox: bool,
}

impl Root {
    const fn chromium(name: &'static str, path: &'static str, base: Base) -> Self {
        Self {
            name,
            path,
            base,
            firefox: false,
        }
    }

    const fn firefox(name: &'static str, path: &'static str, base: Base) -> Self {
        Self {
            name,
            path,
            base,
            firefox: true,
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) const ROOTS: &[Root] = &[
    Root::chromium("Brave", "BraveSoftware/Brave-Browser", Base::Config),
    Root::chromium(
        "Brave",
        ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
        Base::Home,
    ),
    Root::chromium("Chrome", "google-chrome", Base::Config),
    Root::chromium(
        "Chrome",
        ".var/app/com.google.Chrome/config/google-chrome",
        Base::Home,
    ),
    Root::chromium("Chromium", "chromium", Base::Config),
    Root::chromium(
        "Chromium",
        ".var/app/org.chromium.Chromium/config/chromium",
        Base::Home,
    ),
    Root::chromium("Edge", "microsoft-edge", Base::Config),
    Root::chromium(
        "Edge",
        ".var/app/com.microsoft.Edge/config/microsoft-edge",
        Base::Home,
    ),
    Root::chromium("Vivaldi", "vivaldi", Base::Config),
    Root::chromium(
        "Vivaldi",
        ".var/app/com.vivaldi.Vivaldi/config/vivaldi",
        Base::Home,
    ),
    Root::firefox("Firefox", ".mozilla/firefox", Base::Home),
    Root::firefox(
        "Firefox",
        "snap/firefox/common/.mozilla/firefox",
        Base::Home,
    ),
    Root::firefox(
        "Firefox",
        ".var/app/org.mozilla.firefox/.mozilla/firefox",
        Base::Home,
    ),
    Root::firefox("Zen", ".zen", Base::Home),
    Root::firefox("Zen", ".var/app/app.zen_browser.zen/.zen", Base::Home),
    Root::firefox("LibreWolf", ".librewolf", Base::Home),
    Root::firefox(
        "LibreWolf",
        ".var/app/io.gitlab.librewolf-community/.librewolf",
        Base::Home,
    ),
    Root::firefox("Waterfox", ".waterfox", Base::Home),
    Root::firefox(
        "Waterfox",
        ".var/app/net.waterfox.waterfox/.waterfox",
        Base::Home,
    ),
    Root::firefox("Floorp", ".floorp", Base::Home),
    Root::firefox("Floorp", ".var/app/one.ablaze.floorp/.floorp", Base::Home),
];

#[cfg(target_os = "macos")]
pub(super) const ROOTS: &[Root] = &[
    Root::chromium("Brave", "BraveSoftware/Brave-Browser", Base::Config),
    Root::chromium("Chrome", "Google/Chrome", Base::Config),
    Root::chromium("Chromium", "Chromium", Base::Config),
    Root::chromium("Edge", "Microsoft Edge", Base::Config),
    Root::chromium("Vivaldi", "Vivaldi", Base::Config),
    Root::firefox(
        "Firefox",
        "Library/Application Support/Firefox/Profiles",
        Base::Home,
    ),
    Root::firefox(
        "Zen",
        "Library/Application Support/zen/Profiles",
        Base::Home,
    ),
    Root::firefox(
        "LibreWolf",
        "Library/Application Support/librewolf/Profiles",
        Base::Home,
    ),
    Root::firefox(
        "Waterfox",
        "Library/Application Support/Waterfox/Profiles",
        Base::Home,
    ),
    Root::firefox(
        "Floorp",
        "Library/Application Support/Floorp/Profiles",
        Base::Home,
    ),
];

#[cfg(windows)]
pub(super) const ROOTS: &[Root] = &[
    Root::chromium(
        "Brave",
        "BraveSoftware/Brave-Browser/User Data",
        Base::Local,
    ),
    Root::chromium("Chrome", "Google/Chrome/User Data", Base::Local),
    Root::chromium("Chromium", "Chromium/User Data", Base::Local),
    Root::chromium("Edge", "Microsoft/Edge/User Data", Base::Local),
    Root::chromium("Vivaldi", "Vivaldi/User Data", Base::Local),
    Root::firefox("Firefox", "Mozilla/Firefox/Profiles", Base::Config),
    Root::firefox("Zen", "zen/Profiles", Base::Config),
    Root::firefox("LibreWolf", "librewolf/Profiles", Base::Config),
];

pub struct Jar {
    pub name: &'static str,
    pub(super) path: PathBuf,
    pub(super) firefox: bool,
}

/// Every browser profile on this machine whose cookie jar can be read, named
/// once each.
pub fn jars() -> Vec<Jar> {
    let home = directories::UserDirs::new()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .unwrap_or_default();

    let mut list = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for root in ROOTS {
        let base = match root.base {
            Base::Home => home.clone(),
            Base::Config => config(&home),
            Base::Local => local(&home),
        };

        let dir = base.join(root.path);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let profile = entry.file_name().to_string_lossy().into_owned();
            if !entry.path().is_dir() || profile.starts_with('.') || special(&profile) {
                continue;
            }

            let path = if root.firefox {
                entry.path().join("cookies.sqlite")
            } else {
                let network = entry.path().join("Network").join("Cookies");
                if network.is_file() {
                    network
                } else {
                    entry.path().join("Cookies")
                }
            };

            if !path.is_file() || !seen.insert(path.clone()) {
                continue;
            }

            list.push(Jar {
                name: root.name,
                path,
                firefox: root.firefox,
            });
        }
    }

    list
}

/// A per-user folder: the environment variable the desktop sets, or the
/// folder under the home it defaults to.
#[cfg(any(target_os = "linux", windows))]
fn env_or(var: &str, fallback: &str, home: &std::path::Path) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(fallback))
}

#[cfg(target_os = "linux")]
fn config(home: &std::path::Path) -> PathBuf {
    env_or("XDG_CONFIG_HOME", ".config", home)
}

#[cfg(target_os = "linux")]
fn local(home: &std::path::Path) -> PathBuf {
    env_or("XDG_DATA_HOME", ".local/share", home)
}

#[cfg(target_os = "macos")]
fn config(home: &std::path::Path) -> PathBuf {
    home.join("Library/Application Support")
}

#[cfg(target_os = "macos")]
fn local(home: &std::path::Path) -> PathBuf {
    config(home)
}

#[cfg(windows)]
fn config(home: &std::path::Path) -> PathBuf {
    env_or("APPDATA", "AppData/Roaming", home)
}

#[cfg(windows)]
fn local(home: &std::path::Path) -> PathBuf {
    env_or("LOCALAPPDATA", "AppData/Local", home)
}

pub(super) fn special(profile: &str) -> bool {
    matches!(
        profile,
        "Guest Profile" | "System Profile" | "Crash Reports"
    )
}
