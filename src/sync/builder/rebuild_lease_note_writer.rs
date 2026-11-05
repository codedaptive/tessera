//! Remember the lease's writer lock (4fdda779 fences.ts:70-73).

use super::rebuild_lease::RebuildLease;

impl RebuildLease {
    /// Record ownership so ending the lease releases writer.pid before rebuild.pid.
    pub(crate) fn note_writer(&mut self) {
        self.holds_writer = true;
    }
}
