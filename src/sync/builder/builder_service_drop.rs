//! `BuilderService`'s drop: a dropped service stops.

use std::time::Duration;

use super::BuilderService;

impl Drop for BuilderService {
    /// `stop` with no grace: the holds are released at once, but for one whose job is still running.
    fn drop(&mut self) {
        self.stop(Duration::ZERO);
    }
}
