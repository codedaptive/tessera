//! Read writer-lock ownership (4fdda779 fences.ts:75-77).

use super::rebuild_lease::RebuildLease;

impl RebuildLease {
    /// Whether a lease job took writer.pid for this lease.
    pub(crate) fn writer(&self) -> bool {
        self.holds_writer
    }
}
