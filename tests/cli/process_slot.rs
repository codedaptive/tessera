//! Slot for coordinating process-spawning tests within the tests/cli binary only.
//! Server tests run alone so short spawns cannot starve their reply waits; short spawns share the slot.

use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

static PROCESSES: RwLock<()> = RwLock::new(());

enum ProcessSlot {
    Alone {
        _held: RwLockWriteGuard<'static, ()>,
    },
    Shared {
        _held: RwLockReadGuard<'static, ()>,
    },
}

/// Coordinates process-spawning tests in the tests/cli binary only, not other test binaries.
/// `alone` holds the write side, excluding all other holders; otherwise tests share the read side.
/// Bind it to a named local as the test's FIRST statement (`let _slot = process_slot(..);`, never `_`)
/// so it drops after the fixtures. Helpers never take it: std's RwLock is not reentrant.
#[must_use]
pub(crate) fn process_slot(alone: bool) -> impl Sized {
    if alone {
        ProcessSlot::Alone {
            _held: PROCESSES.write().unwrap_or_else(PoisonError::into_inner),
        }
    } else {
        ProcessSlot::Shared {
            _held: PROCESSES.read().unwrap_or_else(PoisonError::into_inner),
        }
    }
}
