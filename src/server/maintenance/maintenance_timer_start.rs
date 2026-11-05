//! `MaintenanceTimer::start`: poll immediately, then sleep to each scheduling boundary.

use super::{MaintenanceTimer, MaintenanceWindow};
use std::sync::{Arc, Mutex};
use std::time::Duration;

impl MaintenanceTimer {
    /// `longest_wait` bounds how long a wall-clock jump goes unnoticed, not how late a due window runs.
    pub fn start(window: MaintenanceWindow, longest_wait: Duration) -> MaintenanceTimer {
        let window = Arc::new(window);
        let worker = window.clone();
        let thread = std::thread::spawn(move || loop {
            worker.poll();
            let Some(delay) = worker.next_check_in() else {
                return;
            };
            let state = worker.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.stopped {
                return;
            }
            drop(worker.changed
                .wait_timeout(state, Duration::from_millis(delay).min(longest_wait))
                .unwrap_or_else(|e| e.into_inner()));
        });
        MaintenanceTimer { window, thread: Mutex::new(Some(thread)) }
    }
}
