//! Drain a unit-test service before its repository guards can remove their trees.

use std::time::Duration;

use super::await_condition::await_condition;
use super::TestService;

// The hang guard: a teardown or a runner still running 60 s after stop returns is a hung test. Every wait ends on an
// event (the teardown's end, the runner's end), never a polling sleep.
const END_WAIT: Duration = Duration::from_secs(60);

impl Drop for TestService {
    fn drop(&mut self) {
        self.0.stop(END_WAIT);
        // Stop returns at its bound, or at once when the test already stopped the service, so its teardown may still
        // hold roots: wait for it, so every hold is released before the trees go.
        let torn_down = self.0.await_teardown(END_WAIT).is_some();
        // A test that stopped earlier with zero grace left the runner unjoined, so its end is awaited too.
        let ended = await_condition(&self.0.shared.changed, self.0.shared.lock(), |state| state.runner_done, END_WAIT);
        if !(torn_down && ended) {
            // Residual limit: production stop can detach a job past the ceiling. Do not turn an existing unwind
            // into an abort, but never report a successful test when its teardown has not observed both ends.
            eprintln!("test service teardown timed out: a writer may outlive its scratch tree");
            if !std::thread::panicking() {
                panic!("test service teardown or runner did not end within 60 s of stop returning");
            }
        }
    }
}
