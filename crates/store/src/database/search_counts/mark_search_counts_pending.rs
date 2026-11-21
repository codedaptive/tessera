//! `mark_search_counts_pending`: mark a store's BM25 counts as not built yet.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;

/// Upsert `SEARCH_COUNTS_PENDING_KEY` = `1` (stamped 0) into `project_metadata` on `rows`; a flag already set stays
/// set. The upsert goes straight to `rows`, outside any write transaction, so no revision moves.
pub(in crate::database) fn mark_search_counts_pending(rows: &dyn RowStore) -> Result<(), StoreError> {
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(SEARCH_COUNTS_PENDING_KEY.to_string())),
        ("value".to_string(), TypedValue::Text("1".to_string())),
        ("updated_at".to_string(), TypedValue::Int(0)),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()])
        .map(|_| ())
        .map_err(StoreError::Kit)
}
