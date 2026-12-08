//! `FailedParseCountAt for Store`: a full index's failed-parse, no-extractor and fallback-only files at given paths.

use super::failed_parse_count_at::FailedParseCountAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::fallback_only_rows_count::fallback_only_rows_count;
use crate::database::counts::missing_symbols_count::missing_symbols_count;
use crate::database::counts::no_extractor_rows_count::no_extractor_rows_count;
use crate::database::query::text_in_chunks::text_in_chunks;

/// On an overlay write handle (`LayeredStore::into_store`), the stack's answer (`FailedParseCountAt for
/// LayeredStore`). Otherwise one query over `files` per `IN_CHUNK` paths (`text_in_chunks`), by the per-file rule
/// the matching count uses: `Store::failed_parse_count`'s (`missing_symbols_count`), `Store::no_extractor_count`'s
/// (`no_extractor_rows_count`) and `Store::fallback_only_count`'s (`fallback_only_rows_count`); no paths run no query.
impl FailedParseCountAt for Store {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.failed_parse_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += missing_symbols_count(self, Some(chunk))?;
        }
        Ok(count)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.no_extractor_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += no_extractor_rows_count(self, Some(chunk))?;
        }
        Ok(count)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fallback_only_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += fallback_only_rows_count(self, Some(chunk))?;
        }
        Ok(count)
    }
}
