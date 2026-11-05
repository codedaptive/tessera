//! Check that a queued lease job may start (4fdda779 fences.ts:65-68).

use super::rebuild_lease::RebuildLease;

impl RebuildLease {
    /// Refuse after unfence begins, even while its jobs are still draining.
    pub(crate) fn assert_live(&self) -> Result<(), String> {
        if self.ending || self.released {
            Err(format!("the index lease for {} ended", self.root))
        } else {
            Ok(())
        }
    }
}
