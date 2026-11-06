//! `delete_edge_rows`: inside a write transaction, delete edges by row id.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::text_in_chunks::IN_CHUNK;

/// Delete the `edges` rows whose `id` is in `edge_ids` on `rows` (the caller's transaction), one `DELETE ... WHERE
/// id IN (...)` per `IN_CHUNK` ids in the order given (the fork's `deleteEdgesByIds`). Returns the rows removed: an
/// unknown id removes nothing and a repeated one counts once.
pub(in crate::store::database) fn delete_edge_rows(
    rows: &dyn RowStore,
    edge_ids: &[i64],
) -> Result<usize, StoreError> {
    let mut removed = 0;
    for chunk in edge_ids.chunks(IN_CHUNK) {
        let values = chunk.iter().map(|id| TypedValue::Int(*id)).collect();
        let predicate = StoragePredicate::In(Column::new("edges", "id"), values);
        removed += rows.delete("edges", &predicate).map_err(StoreError::Kit)?;
    }
    Ok(removed)
}
