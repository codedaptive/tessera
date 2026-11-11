//! `RebuildLease::assert_live` (4fdda779 fences.ts:65-68).

use super::RebuildLease;

impl RebuildLease {
    /// Refuses ("the index lease for <root> ended") once the lease is ending or released. Run when a lease job is
    /// asked for and when it starts.
    pub(crate) fn assert_live(&self) -> Result<(), String> {
        if self.ending || self.released {
            Err(format!("the index lease for {} ended", self.root))
        } else {
            Ok(())
        }
    }
}
