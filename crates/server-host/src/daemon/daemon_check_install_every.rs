//! `Daemon::check_install_every`.

use super::Daemon;
use std::sync::atomic::Ordering;
use std::time::Duration;

impl Daemon {
    /// Checks the install every `every`, recording the first change for the process's main thread to stop on.
    /// Checking the stop flag and recording share stop's slot lock so no change is recorded after stop begins.
    pub fn check_install_every(
        &self,
        every: Duration,
        changed: impl Fn() -> Option<String> + Send + 'static,
    ) {
        let (install_change, stopping) = (self.install_change.clone(), self.stopping.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(every);
            if stopping.load(Ordering::SeqCst) {
                return;
            }
            if let Some(reason) = changed() {
                let mut recorded = install_change.lock().unwrap_or_else(|e| e.into_inner());
                if recorded.is_none() && !stopping.load(Ordering::SeqCst) {
                    *recorded = Some(reason);
                }
                return;
            }
        });
    }
}
