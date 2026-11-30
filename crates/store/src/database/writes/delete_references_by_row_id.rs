//! `Store::delete_references_by_row_id`: remove the references a resolution pass processed, by row id.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;

impl Store {
    /// Delete the `unresolved_refs` rows whose row id (`UnresolvedReference::row_id`) is in `row_ids`, in one
    /// transaction, one `DELETE ... WHERE id IN (...)` per `IN_CHUNK` ids in the order given (the fork's
    /// `deleteReferencesByRowIds`). By row id, never by caller and name, so a sibling reference with the same caller
    /// and name that a later batch has not tried stays (fork #1269). Returns the number of rows removed: an unknown id
    /// removes nothing, and a repeated id counts once.
    /// An overlay write handle (`LayeredStore::into_store`) refuses it (`StoreError::RowIdOnOverlay`) before any
    /// write: a base row id is never written into an overlay.
    pub fn delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        if self.layer.is_some() {
            return Err(StoreError::RowIdOnOverlay { call: "delete_references_by_row_id" });
        }
        self.write_transaction(|rows| delete_reference_rows(rows, row_ids))
    }
}
