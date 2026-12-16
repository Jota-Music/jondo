pub use crate::shared::storage::{dir, path, use_home, use_home_from_env};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};

use crate::settings::views::storage::format::*;

static WRITER: OnceLock<Slot> = OnceLock::new();
static WRITER_STARTED: OnceLock<()> = OnceLock::new();
/// The newest store waiting for the writer. Keeping one slot instead of a queue
/// means a burst of edits settles into a single clone instead of one per edit,
/// which on a large library is the difference between one copy and many.
pub(super) struct Slot {
    pub(super) store: Mutex<Option<Store>>,
    pub(super) ready: Condvar,
}

pub(super) fn writer() -> &'static Slot {
    let slot = WRITER.get_or_init(|| Slot {
        store: Mutex::new(None),
        ready: Condvar::new(),
    });
    WRITER_STARTED.get_or_init(|| {
        let spawned = std::thread::Builder::new()
            .name("jondo-store".to_owned())
            .spawn(move || {
                loop {
                    let Some(store) = take(slot) else {
                        return;
                    };

                    store.write();
                }
            });
        if let Err(error) = spawned {
            log::warn!("cannot start the store writer: {error}");
        }
    });
    slot
}

pub(super) fn take(slot: &'static Slot) -> Option<Store> {
    let mut waiting = slot.store.lock().unwrap_or_else(PoisonError::into_inner);
    while waiting.is_none() {
        waiting = slot
            .ready
            .wait(waiting)
            .unwrap_or_else(PoisonError::into_inner);
    }

    waiting.take()
}
