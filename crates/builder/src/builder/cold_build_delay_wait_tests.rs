use std::time::Duration;

use super::builder_test_support::idle_shared;
use super::cold_build_delay_wait::wait_cold_build_delay;

#[test]
fn a_stop_ends_the_wait_at_once() {
    let (shared, _) = idle_shared("cold-build-delay-stopping");
    shared.lock().stopping = true;
    // Returning from an hour-long wait is the proof: a stopping service is never held up by the knob.
    wait_cold_build_delay(&shared, Duration::from_secs(3600));
}
