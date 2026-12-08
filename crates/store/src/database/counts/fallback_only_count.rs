//! `Store::fallback_only_count`: how many files were read only by the fallback walker.

use super::fallback_only_rows_count::fallback_only_rows_count;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// The number of files read only by the fallback walker (`is_fallback_only`), disjoint from
    /// `failed_parse_count` and `no_extractor_count`. The rows a prefilter keeps are decoded and the rule applied to
    /// each (`fallback_only_rows_count`); it is not a single `COUNT`. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn fallback_only_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::fallback_only_count(layer);
        }
        fallback_only_rows_count(self, None)
    }
}
