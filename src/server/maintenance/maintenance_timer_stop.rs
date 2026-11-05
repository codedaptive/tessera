//! `MaintenanceTimer::stop`: join an idle timer or abandon a builder RPC that its owner will end.

use super::MaintenanceTimer;

impl MaintenanceTimer {
    /// A detached RPC records nothing after it returns. Stopping the builder remains its owner's job.
    pub fn stop(&self) {
        let mut state = self.window.state.lock().unwrap_or_else(|e| e.into_inner());
        state.stopped = true;
        self.window.changed.notify_all();
        let running = state.running;
        drop(state);
        if let Some(thread) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            if !running {
                let _ = thread.join();
            }
        }
    }
}
