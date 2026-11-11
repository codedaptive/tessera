//! `RebuildLease::note_writer` (4fdda779 fences.ts:70-73).

use super::RebuildLease;

impl RebuildLease {
    /// Records that a lease job took `writer.pid`, so ending the lease releases it before `rebuild.pid`.
    pub(crate) fn note_writer(&mut self) {
        self.holds_writer = true;
    }
}
