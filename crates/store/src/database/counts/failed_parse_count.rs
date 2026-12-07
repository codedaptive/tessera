//! `Store::failed_parse_count`: how many files failed to parse.

use super::missing_symbols_count::missing_symbols_count;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// The number of files the fork's `getIndexHealth` lists, as needing a re-index or as having parse errors
    /// (`::shared::missing_symbols`): SPEC rule 46's `not-indexed` files, whose symbols are missing. The rows a
    /// prefilter keeps are decoded and the rule applied to each (`missing_symbols_count`); it is not a single
    /// `COUNT`. On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`FileReads for LayeredStore`).
    pub fn failed_parse_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::failed_parse_count(layer);
        }
        missing_symbols_count(self, None)
    }
}
