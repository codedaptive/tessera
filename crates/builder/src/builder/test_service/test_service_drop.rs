//! Drain a unit-test service before its repository guards can remove their trees.

use std::time::Duration;

use super::TestService;

// Test teardown has a 60 s ceiling; stop waits on the runner's end condition, never a polling sleep.
const END_WAIT: Duration = Duration::from_secs(60);

impl Drop for TestService {
    fn drop(&mut self) {
        self.0.stop(END_WAIT);
        let ended = self.0.shared.lock().runner_done;
        if !ended {
            // Residual limit: production stop can detach a job past the ceiling. Do not turn an existing unwind
            // into an abort, but never report a successful test when its teardown has not observed runner end.
            eprintln!("test service teardown timed out: a writer may outlive its scratch tree");
            if !std::thread::panicking() {
                panic!("test service runner did not end within 60 s");
            }
        }
    }
}
