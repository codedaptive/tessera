//! `delete_reference_rows`: inside a write transaction, delete `unresolved_refs` rows by row id.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::IN_CHUNK;

/// Delete the `unresolved_refs` rows whose row id is in `row_ids` on `rows` (the caller's transaction), one
/// `DELETE ... WHERE id IN (...)` per `IN_CHUNK` ids in the order given. Returns the number of rows removed: an
/// unknown id removes nothing, and a repeated id counts once. `Store::delete_references_by_row_id` and
/// `Store::persist_resolve_batch` run it.
pub(in crate::database) fn delete_reference_rows(
    rows: &dyn RowStore,
    row_ids: &[i64],
) -> Result<usize, StoreError> {
    let mut removed = 0;
    for chunk in row_ids.chunks(IN_CHUNK) {
        removed += rows
            .delete("unresolved_refs", &ids_in(chunk))
            .map_err(StoreError::Kit)?;
    }
    Ok(removed)
}

/// `unresolved_refs.id IN (ids)`.
fn ids_in(ids: &[i64]) -> StoragePredicate {
    let values = ids.iter().map(|id| TypedValue::Int(*id)).collect();
    StoragePredicate::In(Column::new("unresolved_refs", "id"), values)
}
