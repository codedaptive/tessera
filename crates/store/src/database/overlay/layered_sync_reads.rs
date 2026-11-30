//! `SyncReads for LayeredStore`: the sync reads over a stack.

use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;

/// Each read runs the pin check first (`shadowed_reads` or `require_current_pin`). `metadata` answers the overlay's
/// value for the key when it has one, else the base's. The two synthesis checks answer true when the overlay does,
/// or when the base does at a path whose base content the overlay leaves visible (`ShadowedReads::hides_content`):
/// a base row at a path the overlay content-shadows no longer counts, but a base synthesized edge or synthesis input
/// that an overlay synthesis replace hid or left out still does (the overlay's `synthesis_inputs` cannot name a base
/// file), so the checks err toward synthesis being due.
impl SyncReads for LayeredStore {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.require_current_pin()?;
        match self.overlay.metadata(key)? {
            Some(value) => Ok(Some(value)),
            None => self.base.metadata(key),
        }
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        self.layered_distinct_node_names()
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_pending_references_in_files_after(files, after, limit, prerequisites)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(self.overlay.has_synthesized_edges_touching_file(path)?
            || (!shadow.hides_content(path) && self.base.has_synthesized_edges_touching_file(path)?))
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(self.overlay.was_synthesis_input(path)? || (!shadow.hides_content(path) && self.base.was_synthesis_input(path)?))
    }
}
