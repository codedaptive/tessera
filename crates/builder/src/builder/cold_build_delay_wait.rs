//! `wait_cold_build_delay`: the cold build's test-knob wait, ended early by a stop (4fdda779 cold-build.ts:145-157).

use std::time::{Duration, Instant};

use super::service_shared::ServiceShared;

/// Waits `delay` on the service's condition, returning at once if the service is stopping or as soon as it starts
/// to, so a knob set to hours never holds up `stop`. The lock is released while waiting and dropped on return.
/// `parking` runs with the lock held immediately before each condition wait. Production passes a no-op; a test uses
/// it to know the waiter is parked: the lock is released only inside the condition wait, so a lock taken after
/// `parking` ran can only be had once the waiter is parked. Returns true when it returned because the service is
/// stopping, false when the delay ran out.
pub(super) fn wait_cold_build_delay(shared: &ServiceShared, delay: Duration, mut parking: impl FnMut()) -> bool {
    let deadline = Instant::now() + delay;
    let mut state = shared.lock();
    while !state.stopping {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        parking();
        state = shared.wait(state, deadline - now);
    }
    true
}
