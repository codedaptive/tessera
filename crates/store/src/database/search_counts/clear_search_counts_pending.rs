//! `clear_search_counts_pending`: mark a store's BM25 counts as built.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;

/// Delete the `SEARCH_COUNTS_PENDING_KEY` row from `project_metadata` on `rows`; nothing changes when there is none.
/// The delete goes straight to `rows`: inside `Store::write_transaction` it commits with that transaction, and on a
/// store's own rows it moves no revision.
pub(in crate::database) fn clear_search_counts_pending(rows: &dyn RowStore) -> Result<(), StoreError> {
    rows.delete(
        "project_metadata",
        &text_eq("project_metadata", "key", SEARCH_COUNTS_PENDING_KEY),
    )
    .map(|_| ())
    .map_err(StoreError::Kit)
}
