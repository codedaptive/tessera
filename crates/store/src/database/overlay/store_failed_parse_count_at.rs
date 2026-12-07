//! `FailedParseCountAt for Store`: a full index's failed-parse files at given paths.

use persistence_kit::StoragePredicate;

use super::failed_parse_count_at::FailedParseCountAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::error_severity_errors::error_severity_errors;
use crate::database::query::text_in_chunks::text_in_chunks;

/// On an overlay write handle (`LayeredStore::into_store`), the stack's answer (`FailedParseCountAt for
/// LayeredStore`). Otherwise one `COUNT` over `files` per `IN_CHUNK` paths (`text_in_chunks`), by the predicate
/// `Store::failed_parse_count` counts with (`error_severity_errors`); no paths run no query.
impl FailedParseCountAt for Store {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.failed_parse_count_at(paths);
        }
        let rows = self.rows();
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            let predicate = StoragePredicate::And(vec![error_severity_errors(), chunk]);
            count += rows.count("files", Some(&predicate)).map_err(StoreError::Kit)?;
        }
        Ok(count)
    }
}
