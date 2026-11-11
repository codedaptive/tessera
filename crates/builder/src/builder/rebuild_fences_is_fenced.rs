//! `RebuildFences::is_fenced` (4fdda779 fences.ts:98-101).

use std::path::Path;

use super::root_key::root_key;
use super::RebuildFences;

impl RebuildFences {
    /// Whether `root` (however spelled) has a lease, from its `fence` until its locks are released.
    pub(crate) fn is_fenced(&self, root: &Path) -> bool {
        self.leases.contains_key(&root_key(root))
    }
}
