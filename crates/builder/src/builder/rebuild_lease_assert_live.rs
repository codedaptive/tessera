//! `RebuildLease::assert_live` (4fdda779 fences.ts:65-68).

use super::RebuildLease;

impl RebuildLease {
    /// Refuses ("the index lease for <root> ended") once the lease is ending or released. Meant for a lease job to
    /// run when it is asked for and when it starts; only `RebuildFences::require_live` calls it yet.
    pub(crate) fn assert_live(&self) -> Result<(), String> {
        if self.ending || self.released {
            Err(format!("the index lease for {} ended", self.root))
        } else {
            Ok(())
        }
    }
}
