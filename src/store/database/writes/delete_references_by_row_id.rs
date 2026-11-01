//! `Store::delete_references_by_row_id`: remove the references a resolution pass processed, by row id.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::text_in_chunks::IN_CHUNK;

impl Store {
    /// Delete the `unresolved_refs` rows whose row id (`UnresolvedReference::row_id`) is in `row_ids`, in one
    /// transaction, one `DELETE ... WHERE id IN (...)` per `IN_CHUNK` ids in the order given (the fork's
    /// `deleteReferencesByRowIds`). By row id, never by caller and name, so a sibling reference with the same caller
    /// and name that a later batch has not tried stays (fork #1269). Returns the number of rows removed: an unknown id
    /// removes nothing, and a repeated id counts once.
    pub fn delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        self.write_transaction(|rows| {
            let mut removed = 0;
            for chunk in row_ids.chunks(IN_CHUNK) {
                removed += rows
                    .delete("unresolved_refs", &ids_in(chunk))
                    .map_err(StoreError::Kit)?;
            }
            Ok(removed)
        })
    }
}

/// `unresolved_refs.id IN (ids)`.
fn ids_in(ids: &[i64]) -> StoragePredicate {
    let values = ids.iter().map(|id| TypedValue::Int(*id)).collect();
    StoragePredicate::In(Column::new("unresolved_refs", "id"), values)
}
