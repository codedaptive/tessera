//! `OpenProjects::close_idle`.

use super::OpenProjects;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

impl OpenProjects {
    /// Closes every project unused for the idle timeout as of `now`, tells the release hook their roots, and
    /// returns them, oldest first. A project a call is still using is kept (its handle is shared beyond the
    /// table) and looked at again on the next pass. Nothing closes when the timeout is None.
    pub fn close_idle(&self, now: Instant) -> Vec<PathBuf> {
        let Some(idle) = self.idle else {
            return Vec::new();
        };
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let (closing, kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut table.rows).into_iter().partition(|r| {
                now.saturating_duration_since(r.used_at) >= idle
                    && Arc::strong_count(&r.handle) == 1
            });
        table.rows = kept;
        drop(table);
        let roots: Vec<PathBuf> = closing.into_iter().map(|row| row.root).collect();
        self.tell_released(&roots);
        roots
    }
}
