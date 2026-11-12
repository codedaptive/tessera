//! Drain a unit-test service before its repository guards can remove their trees.

use std::time::Duration;

use super::await_condition::await_condition;
use super::TestService;

// The hang guard: a runner still running 60 s after stop returns is a hung test. Both waits end on the runner's end
// event, never a polling sleep.
const END_WAIT: Duration = Duration::from_secs(60);

impl Drop for TestService {
    fn drop(&mut self) {
        self.0.stop(END_WAIT);
        // Stop returns at once when the test already stopped the service, so the runner's end is awaited here.
        let ended = await_condition(&self.0.shared.changed, self.0.shared.lock(), |state| state.runner_done, END_WAIT);
        if !ended {
            // Residual limit: production stop can detach a job past the ceiling. Do not turn an existing unwind
            // into an abort, but never report a successful test when its teardown has not observed runner end.
            eprintln!("test service teardown timed out: a writer may outlive its scratch tree");
            if !std::thread::panicking() {
                panic!("test service runner did not end within 60 s of stop returning");
            }
        }
    }
}
