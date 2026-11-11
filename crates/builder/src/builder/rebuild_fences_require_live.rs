//! `RebuildFences::require_live` (4fdda779 fences.ts:147-153).

use std::path::Path;

use super::root_key::root_key;
use super::{RebuildFences, RebuildLease};

impl RebuildFences {
    /// The live lease of `root`, for a job that needs one. Refused with "no index lease is held for <root>" when
    /// there is none, and with `RebuildLease::assert_live`'s refusal when it is ending.
    pub(crate) fn require_live(&mut self, root: &str) -> Result<&mut RebuildLease, String> {
        let lease = self
            .leases
            .get_mut(&root_key(Path::new(root)))
            .ok_or_else(|| format!("no index lease is held for {root}"))?;
        lease.assert_live()?;
        Ok(lease)
    }
}
