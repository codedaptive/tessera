//! Find the lease a CLI job needs (4fdda779 fences.ts:148-153).

use std::path::Path;

use super::rebuild_fences::RebuildFences;
use super::rebuild_lease::RebuildLease;
use super::root_key::root_key;

impl RebuildFences {
    /// Refuse a missing or ending lease before a job is queued or started.
    pub(crate) fn require_live(&mut self, root: &str) -> Result<&mut RebuildLease, String> {
        let lease = self.leases.get_mut(&root_key(Path::new(root)))
            .ok_or_else(|| format!("no index lease is held for {root}"))?;
        lease.assert_live()?;
        Ok(lease)
    }
}
