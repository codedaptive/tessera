//! `OpenProjects::next_due`, for the idle closer.

use super::{OpenProjects, ProjectTable};
use std::time::Instant;

impl OpenProjects {
    /// When the least recently used project in `table` becomes idle; None when the table is empty or nothing
    /// ever idles out. The rows are in last-use order, so the first one is due first.
    pub(super) fn next_due(&self, table: &ProjectTable) -> Option<Instant> {
        let idle = self.idle?;
        table.rows.first().map(|row| row.used_at + idle)
    }
}
