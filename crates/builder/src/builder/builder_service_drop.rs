//! `BuilderService`'s drop: a dropped service stops.

use std::time::Duration;

use super::BuilderService;

impl Drop for BuilderService {
    /// Zero-grace stop with bounded teardown, except the busy hold. An explicitly stopped service does nothing.
    fn drop(&mut self) {
        self.stop(Duration::ZERO);
    }
}
