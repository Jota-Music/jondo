use std::path::{Path, PathBuf};

use crate::shared::i18n::t;

use super::stage_dir;

/// The APK is always the artifact the system installer owns.
pub(super) fn native() -> bool {
    true
}

/// Stages the APK in the app's private files dir so the Java `FileProvider`
/// can expose it to the system package installer.
pub(super) fn dir() -> Result<PathBuf, String> {
    let dir = crate::settings::views::storage::dir()
        .map(|dir| dir.join("updates"))
        .ok_or_else(|| t("No folder to save the update").to_owned())?;
    stage_dir(dir)
}

pub(super) fn install(staged: &Path) -> Result<PathBuf, String> {
    let target = dir()?.join("jondo.apk");
    std::fs::rename(staged, &target).map_err(|error| format!("Stage APK: {error}"))?;
    Ok(target)
}
