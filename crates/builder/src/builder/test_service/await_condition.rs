//! Wait on a condition variable until a condition over the guarded state holds, or a limit passes.

use std::sync::{Condvar, MutexGuard};
use std::time::{Duration, Instant};

/// Holds `guard` until `done` is true of the state, rechecking after each notification on `changed`, and gives up
/// once `limit` has passed. Returns whether `done` held. The lock is released only while waiting; a poisoned lock
/// is taken as it is, since the state it guards is still what the condition reads.
pub(super) fn await_condition<T>(
    changed: &Condvar,
    mut guard: MutexGuard<'_, T>,
    done: impl Fn(&T) -> bool,
    limit: Duration,
) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if done(&guard) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        guard = changed.wait_timeout(guard, deadline - now).unwrap_or_else(|e| e.into_inner()).0;
    }
}
