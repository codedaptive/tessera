//! `delete_node_search_counts`: inside a write transaction, remove one node's BM25 counts.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;

/// Delete the `search_lengths` and `search_terms` rows of the node `node_id` on `rows` (the caller's transaction).
/// A node with no count rows deletes nothing.
pub(in crate::database) fn delete_node_search_counts(
    rows: &dyn RowStore,
    node_id: &str,
) -> Result<(), StoreError> {
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &text_eq(table, "node_id", node_id))
            .map_err(StoreError::Kit)?;
    }
    Ok(())
}
