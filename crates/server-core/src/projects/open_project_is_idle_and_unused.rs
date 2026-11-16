//! `OpenProject::is_idle_and_unused`.

use super::OpenProject;
use std::sync::Arc;
use std::time::{Duration, Instant};

impl OpenProject {
    /// Whether this row has gone unused for `idle` as of `now` and no call holds its handle beyond the table:
    /// the rows `close_idle` may close and the pin check is asked about.
    pub(super) fn is_idle_and_unused(&self, now: Instant, idle: Duration) -> bool {
        now.saturating_duration_since(self.used_at) >= idle && Arc::strong_count(&self.handle) == 1
    }
}
