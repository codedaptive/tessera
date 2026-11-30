//! `Store::was_synthesis_input`: whether the last synthesis read a file.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::text_eq::text_eq;

impl Store {
    /// True when `synthesis_inputs` holds `path`: the last `Store::replace_synthesized_edges` named it among its
    /// inputs and the file is still indexed (the fork's `wasSynthesisInput`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::was_synthesis_input(layer, path);
        }
        let predicate = text_eq("synthesis_inputs", "file_path", path);
        self.rows()
            .count("synthesis_inputs", Some(&predicate))
            .map(|found| found > 0)
            .map_err(StoreError::Kit)
    }
}
