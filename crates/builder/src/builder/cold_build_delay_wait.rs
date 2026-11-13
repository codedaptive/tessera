//! `wait_cold_build_delay`: the cold build's test-knob wait, ended early by a stop (4fdda779 cold-build.ts:145-157).

use std::time::{Duration, Instant};

use super::service_shared::ServiceShared;

/// Waits `delay` on the service's condition, returning at once if the service is stopping or as soon as it starts
/// to, so a knob set to hours never holds up `stop`. The lock is released while waiting and dropped on return.
pub(super) fn wait_cold_build_delay(shared: &ServiceShared, delay: Duration) {
    let deadline = Instant::now() + delay;
    let mut state = shared.lock();
    while !state.stopping {
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        state = shared.wait(state, deadline - now);
    }
}
