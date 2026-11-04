//! Serializes status-calling tests so they do not compete for sync's shared measurement capacity, and ends
//! measurements before each test removes its fixture.

use std::sync::{Mutex, MutexGuard, PoisonError};

static STATUS_CALLS: Mutex<()> = Mutex::new(());

struct StatusCalls {
    _held: MutexGuard<'static, ()>,
}

/// The returned value holds the lock until dropped and ends measurements before releasing it.
/// Bind it to a named local (`let _status = ...`) declared after the fixture, because `_` drops at once.
#[must_use]
pub(crate) fn status_calls() -> impl Sized {
    StatusCalls {
        _held: STATUS_CALLS.lock().unwrap_or_else(PoisonError::into_inner),
    }
}

impl Drop for StatusCalls {
    fn drop(&mut self) {
        // Drop runs before the guard field drops, so measurements end while the lock is still held.
        tessera::sync::end_freshness_measurements();
    }
}
