//! `Store::no_extractor_count`: how many files are stored with no symbols because no extractor reads them.

use super::no_extractor_rows_count::no_extractor_rows_count;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// SPEC rule 46 (b): the number of files stored with no symbols because no extractor reads their language
    /// (`is_no_extractor`), disjoint from `failed_parse_count`. The rows a prefilter keeps are decoded and the rule
    /// applied to each (`no_extractor_rows_count`); it is not a single `COUNT`. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn no_extractor_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::no_extractor_count(layer);
        }
        no_extractor_rows_count(self, None)
    }
}
