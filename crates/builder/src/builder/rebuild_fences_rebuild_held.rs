//! `RebuildFences::rebuild_held` (4fdda779 fences.ts:103-109).

use std::path::Path;

use super::RebuildFences;
use ::host_lock::writer::is_rebuild_in_progress;

impl RebuildFences {
    /// Whether a rebuild keeps readers and the builder's own writers off `root`: another live process holds its
    /// `rebuild.pid`, or this service fenced it.
    pub(crate) fn rebuild_held(&self, root: &Path) -> bool {
        is_rebuild_in_progress(root) || self.is_fenced(root)
    }
}
