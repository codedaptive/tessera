//! Serializes status-calling tests, extends the measurement timeout, and ends workers before fixture removal.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

// Tests need measured Changes-since-index counts even under load, not unknown after a short timeout.
// set_default_measurement_timeout saturates this at u64::MAX nanoseconds (about 584 years);
// the owner wait subtracts elapsed time from that bound. Production retains its 8 s default.
const STATUS_MEASUREMENT_BOUND: Duration = Duration::MAX;

static STATUS_CALLS: Mutex<()> = Mutex::new(());

struct StatusCalls {
    _held: MutexGuard<'static, ()>,
}

/// The returned value holds the lock until dropped and ends measurements before releasing it.
/// Bind it to a named local (`let _status = ...`) declared after the fixture, because `_` drops at once.
#[must_use]
pub(crate) fn status_calls() -> impl Sized {
    let _held = STATUS_CALLS.lock().unwrap_or_else(PoisonError::into_inner);
    // This process-wide default is local to the tests/tools process; sync tests in the lib test process
    // retain the 8 s default. The status tool and the test below construct options from this default.
    // status_lock_audit.rs checks that detected status-calling tests take the guard before their first call.
    tessera::sync::set_default_measurement_timeout(STATUS_MEASUREMENT_BOUND);
    StatusCalls { _held }
}

impl Drop for StatusCalls {
    fn drop(&mut self) {
        // Drop ends measurements while the lock is held; shutdown waits for workers without a total time bound.
        tessera::sync::end_freshness_measurements();
    }
}

#[test]
fn tools_status_calls_set_a_measurement_bound_load_cannot_expire() {
    let _status = status_calls();
    assert_eq!(
        tessera::sync::ChangesSinceIndexOptions::default().timeout,
        Duration::from_nanos(u64::MAX),
        "status tests need a bound no machine load can expire"
    );
}
