//! `Store::fallback_only_counts_by_extension`: the files `fallback_only_count` counts, by extension.

use std::collections::BTreeMap;

use super::fallback_only_rows::fallback_only_rows;
use super::tally_by_extension::tally_by_extension;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// The files `fallback_only_count` counts, keyed by lowercase extension (`extension_key`); a file with no
    /// extension is left out, so the sum over the map can be less than the count. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::fallback_only_counts_by_extension(layer);
        }
        Ok(tally_by_extension(&fallback_only_rows(self, None)?))
    }
}
