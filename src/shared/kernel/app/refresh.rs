//! When cached content is asked for again.
//!
//! Jota walks the whole cache every four hours and revalidates what it finds.
//! Jondo paints the cached page first and asks the source again when it is older
//! than the window the caller gives, so what the user looks at is never stale
//! and a slow source never holds the page: the copy on screen stays while the
//! new one lands.

use crate::shared::kernel::app::clock::now_ms;

/// How old a cached page may be before it is asked for again.
pub const AFTER: i64 = 4 * 60 * 60 * 1000;

/// Whether an entry saved at that moment is older than the window given.
pub fn stale(saved: i64, fresh_for: i64) -> bool {
    now_ms().saturating_sub(saved) >= fresh_for
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_entry_past_the_window_is_stale() {
        assert!(!stale(now_ms(), AFTER));
        assert!(!stale(now_ms() - AFTER + 1000, AFTER));
        assert!(stale(now_ms() - AFTER - 1000, AFTER));
        assert!(stale(0, AFTER), "an entry with no moment is revalidated");
    }
}
