//! `FailedParseCountAt for Store`: a full index's failed-parse files at given paths.

use super::failed_parse_count_at::FailedParseCountAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::missing_symbols_count::missing_symbols_count;
use crate::database::query::text_in_chunks::text_in_chunks;

/// On an overlay write handle (`LayeredStore::into_store`), the stack's answer (`FailedParseCountAt for
/// LayeredStore`). Otherwise one query over `files` per `IN_CHUNK` paths (`text_in_chunks`), by the per-file rule
/// `Store::failed_parse_count` counts with (`missing_symbols_count`); no paths run no query.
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
}
