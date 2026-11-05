//! Account for this builder's same-pid rebuild locks (4fdda779 fences.ts:103-109).

use std::path::Path;

use super::rebuild_fences::RebuildFences;
use crate::server::writer::is_rebuild_in_progress;

impl RebuildFences {
    /// Another live process rebuilds the root, or this service fenced it.
    pub(crate) fn rebuild_held(&self, root: &Path) -> bool {
        is_rebuild_in_progress(root) || self.is_fenced(root)
    }
}
