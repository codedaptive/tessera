//! Refuse jobs that would open an index being removed (4fdda779 fences.ts:120-126).

use std::path::Path;

use super::rebuild_fences::RebuildFences;

impl RebuildFences {
    /// Keep the root's given spelling in the refusal.
    pub(crate) fn refuse_if_removing(&self, root: &str) -> Result<(), String> {
        if self.is_removing(Path::new(root)) {
            Err(format!("the index of {root} is being removed"))
        } else {
            Ok(())
        }
    }
}
