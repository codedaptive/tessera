//! `OpenProjects::next_due`, for the idle closer.

use super::{OpenProjects, ProjectTable};
use std::time::Instant;

impl OpenProjects {
    /// When the least recently used project in `table` that is not recorded pinned becomes idle; None when every
    /// row is recorded pinned, the table is empty, or nothing ever idles out. The rows are in last-use order, so
    /// the first unpinned one is due first. It reads only the flag `close_idle` recorded and never asks the pin
    /// check, so the idle closer does not spin on a pinned first row: the fork's `scheduleIdleRelease` likewise
    /// arms nothing for a pinned project (`src/mcp/tools.ts`, `if (projectRootPinned(root)) continue;`).
    pub(super) fn next_due(&self, table: &ProjectTable) -> Option<Instant> {
        let idle = self.idle?;
        table
            .rows
            .iter()
            .find(|row| !row.pinned)
            .map(|row| row.used_at + idle)
    }
}
