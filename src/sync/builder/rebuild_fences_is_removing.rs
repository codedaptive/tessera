//! Distinguish removal leases (4fdda779 fences.ts:111-118).

use std::path::Path;

use super::rebuild_fences::RebuildFences;
use super::root_key::root_key;
use super::FenceKind;

impl RebuildFences {
    /// An ending removal still prevents opens until its locks are released.
    pub(crate) fn is_removing(&self, root: &Path) -> bool {
        self.leases.get(&root_key(root)).is_some_and(|lease| lease.kind == FenceKind::Release && !lease.released)
    }
}
