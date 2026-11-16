//! `Daemon::pinned_pass`.

use super::Daemon;
use std::sync::atomic::Ordering;

impl Daemon {
    /// One pass of the pinned opener now, returning when it is done; while a pass runs, this waits for that pass
    /// instead of starting another. A no-op without a builder (nothing opens a pinned root) or once `stop` has
    /// begun. Callers that need the opener's result wait here instead of on a clock.
    pub fn pinned_pass(&self) {
        if self.stopping.load(Ordering::SeqCst) {
            return;
        }
        if let Some(opener) = &self.housekeeping.opener {
            opener.pass();
        }
    }
}
