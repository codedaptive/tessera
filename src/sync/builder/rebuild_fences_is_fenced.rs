//! Whether a root has a lease (4fdda779 fences.ts:99-101).

use std::path::Path;

use super::rebuild_fences::RebuildFences;
use super::root_key::root_key;

impl RebuildFences {
    /// True from fencing until the lease's locks are released.
    pub(crate) fn is_fenced(&self, root: &Path) -> bool {
        self.leases.contains_key(&root_key(root))
    }
}
