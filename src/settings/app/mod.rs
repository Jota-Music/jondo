mod schedule;
pub use crate::settings::domain::SpotifyState;
pub(crate) use schedule::Schedule;

/// A backup may replace the store only when nothing was saved after the pass
/// started. The changed flag drives the library caches, not the swap.
#[cfg(not(target_os = "android"))]
pub(crate) fn accept_backup<T>(
    current: u64,
    started: u64,
    store: T,
    result: &Result<crate::settings::domain::Stats, String>,
) -> Option<(T, bool)> {
    (current == started).then(|| {
        (
            store,
            result.as_ref().is_ok_and(|stats| stats.changed() > 0),
        )
    })
}
