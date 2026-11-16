//! `OpenProjects::close_idle`.

use super::{OpenProject, OpenProjects};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

impl OpenProjects {
    /// Closes every project unused for the idle timeout as of `now` whose root the pin check does not call
    /// pinned, tells the release hook their roots, and returns them, oldest first. A project a call is still
    /// using is kept (its handle is shared beyond the table) and looked at again on the next pass. Nothing closes
    /// when the timeout is None. With a pin check set, the idle and unused roots are taken under the table's
    /// lock, the check is asked once for each with the lock dropped (it may read files, or the table), and the
    /// table is locked again to close those still idle, unused and not pinned; each row asked records its
    /// answer for `next_due`. As the fork's `trimProjects`, which skips a pinned root on the idle pass only
    /// (`src/mcp/tools.ts`, `if (!this.closing && pinned(root)) continue;`), through `projectRootPinned`.
    pub fn close_idle(&self, now: Instant) -> Vec<PathBuf> {
        let Some(idle) = self.idle else {
            return Vec::new();
        };
        let answers = self.ask_pin_check(now, idle);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        for row in table.rows.iter_mut() {
            if let Some(pinned) = answers.as_ref().and_then(|a| a.get(&row.root)) {
                row.pinned = *pinned;
            }
        }
        let (closing, kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut table.rows).into_iter().partition(|r| {
                closes_idle(r, now, idle)
                    && !r.pinned
                    && answers.as_ref().is_none_or(|a| a.contains_key(&r.root))
            });
        table.rows = kept;
        drop(table);
        let roots: Vec<PathBuf> = closing.into_iter().map(|row| row.root).collect();
        self.tell_released(&roots);
        roots
    }

    /// The pin check's answer for each root idle and unused as of `now`, asked outside the table's lock; None
    /// when no check is set.
    fn ask_pin_check(&self, now: Instant, idle: Duration) -> Option<HashMap<PathBuf, bool>> {
        let check = self.pin_check.get()?;
        let candidates: Vec<PathBuf> = {
            let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table
                .rows
                .iter()
                .filter(|r| closes_idle(r, now, idle))
                .map(|r| r.root.clone())
                .collect()
        };
        Some(
            candidates
                .into_iter()
                .map(|root| {
                    let pinned = check(&root);
                    (root, pinned)
                })
                .collect(),
        )
    }
}

/// Whether `row` has gone unused for `idle` as of `now` and no call holds its handle beyond the table.
fn closes_idle(row: &OpenProject, now: Instant, idle: Duration) -> bool {
    now.saturating_duration_since(row.used_at) >= idle && Arc::strong_count(&row.handle) == 1
}
