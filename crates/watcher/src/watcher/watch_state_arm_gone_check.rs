//! `WatchState::arm_gone_check`: check shortly whether a watched folder still exists.

use std::path::Path;
use std::time::{Duration, Instant};

use super::watch_state::WatchState;

/// How long after a watched folder reports its own path it is checked: short, since a stream on a deleted folder
/// can spin until closed (Windows re-arms the failing read thousands of times a second); a delay at all, so a burst
/// costs one check.
const GONE_CHECK_DELAY: Duration = Duration::from_millis(200);

impl WatchState {
    /// The fork's `armGoneCheck`: one check per folder per burst, for the root or a folder with its own watch.
    pub(super) fn arm_gone_check(&mut self, dir: &Path, now: Instant) {
        if self.stopped || self.gone_checks.contains_key(dir) {
            return;
        }
        if dir != self.root && !self.watched.contains_key(dir) {
            return;
        }
        self.gone_checks.insert(dir.to_path_buf(), now + GONE_CHECK_DELAY);
    }
}
