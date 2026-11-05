//! Serializes status-calling tests, gives measurements a generous bound, and ends them before fixture removal.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

// Allow more than production's fork-default 8 s for these fixtures on loaded machines.
// A minute gives them room while still bounding the caller's wait for a measurement.
const STATUS_MEASUREMENT_BOUND: Duration = Duration::from_secs(60);

static STATUS_CALLS: Mutex<()> = Mutex::new(());

struct StatusCalls {
    _held: MutexGuard<'static, ()>,
}

/// The returned value holds the lock until dropped and ends measurements before releasing it.
/// Bind it to a named local (`let _status = ...`) declared after the fixture, because `_` drops at once.
#[must_use]
pub(crate) fn status_calls() -> impl Sized {
    let _held = STATUS_CALLS.lock().unwrap_or_else(PoisonError::into_inner);
    // This process-wide value lives only in the tests/tools binary, separate from the lib binary where sync
    // tests assert the 8 s default. The status tool (read_status_changes.rs) and the test below read it here.
    // status_lock_audit.rs checks that detected status-calling tests take the guard before their first call.
    tessera::sync::set_default_measurement_timeout(STATUS_MEASUREMENT_BOUND);
    StatusCalls { _held }
}

impl Drop for StatusCalls {
    fn drop(&mut self) {
        // Drop runs before the guard field drops, so measurements end while the lock is still held.
        tessera::sync::end_freshness_measurements();
    }
}

#[test]
fn tools_status_calls_set_a_generous_measurement_bound() {
    let _status = status_calls();
    assert_eq!(
        tessera::sync::ChangesSinceIndexOptions::default().timeout,
        std::time::Duration::from_secs(60),
        "status tests need a 60-second measurement bound"
    );
}
