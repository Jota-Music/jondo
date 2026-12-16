use std::time::{Duration, Instant};

const SYNC_DEBOUNCE: Duration = Duration::from_secs(3);
const SYNC_MAX_WAIT: Duration = Duration::from_secs(20);
const SYNC_WATCH: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(crate) struct Schedule {
    first: Option<Instant>,
    armed: Option<Instant>,
    watch: Option<Instant>,
}

impl Schedule {
    /// Whether this frame runs the automatic pass: a pending change fires after
    /// a short quiet spell but never past the cap, and with nothing pending the
    /// watch runs every so often.
    pub(crate) fn due(&mut self, pending: bool, now: Instant) -> bool {
        if pending {
            let first = *self.first.get_or_insert(now);
            let fire =
                (*self.armed.get_or_insert(first + SYNC_DEBOUNCE)).min(first + SYNC_MAX_WAIT);
            if now >= fire {
                self.first = None;
                self.armed = None;
                self.watch = Some(now + SYNC_WATCH);
                return true;
            }

            return false;
        }

        self.first = None;
        self.armed = None;
        let watch = *self.watch.get_or_insert(now + SYNC_WATCH);
        if now >= watch {
            self.watch = Some(now + SYNC_WATCH);
            return true;
        }

        false
    }
}

#[test]
fn a_change_preempts_the_idle_watch() {
    let mut schedule = Schedule::default();
    let now = Instant::now();
    assert!(!schedule.due(false, now));
    assert!(!schedule.due(true, now));
    assert!(schedule.due(true, now + SYNC_DEBOUNCE));
    assert!(!schedule.due(false, now + SYNC_WATCH));
    assert!(schedule.due(false, now + SYNC_DEBOUNCE + SYNC_WATCH));
}
