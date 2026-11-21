//! `search_counts_pending`: whether a store's BM25 counts are not built yet.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;

/// `true` while `rows` holds a `SEARCH_COUNTS_PENDING_KEY` row in `project_metadata`, whatever its value. One
/// primary-key read.
pub(in crate::database) fn search_counts_pending(rows: &dyn RowStore) -> Result<bool, StoreError> {
    let predicate = text_eq("project_metadata", "key", SEARCH_COUNTS_PENDING_KEY);
    let found = rows
        .query_projected("project_metadata", &["key"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(!found.is_empty())
}
