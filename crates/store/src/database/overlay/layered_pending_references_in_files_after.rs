//! `LayeredStore::layered_pending_references_in_files_after`: the pending references of some files over a stack.

use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The rows of `ReferenceReads::pending_references_after` on the stack restricted to references in `files`: the
    /// base's rows the overlay does not hide (ids unchanged), the overlay rows that answer in place of a base row (at
    /// that row's id) and the overlay's own rows (layered ids), at most `limit` above the layered id `after`, in
    /// ascending layered id. Each layer is read through its own `pending_references_in_files_after`. No files give no
    /// rows.
    pub(super) fn layered_pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let in_place: Vec<UnresolvedReference> = self
            .pending_in_place(&shadow, prerequisites)?
            .into_iter()
            .filter(|reference| reference.file_path.as_ref().is_some_and(|path| files.contains(path)))
            .collect();
        self.layered_pending(
            &shadow,
            &in_place,
            after,
            limit,
            |after, limit| self.base.pending_references_in_files_after(files, after, limit, prerequisites),
            |after, limit| self.overlay.pending_references_in_files_after(files, after, limit, prerequisites),
        )
    }
}
