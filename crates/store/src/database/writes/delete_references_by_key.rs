//! `Store::delete_references_by_key`: remove references named by their identifying columns.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::keys::ReferenceKey;
use crate::database::writes::reference_key_rows::reference_key_rows;

impl Store {
    /// Delete every `unresolved_refs` row each of `keys` names, in one transaction; the key-named twin of
    /// `delete_references_by_row_id`. The table has no unique constraint on the key's columns (S-120), so a key
    /// removes all its identical duplicate rows together, and a sibling with any key column different stays. Returns
    /// the number of rows removed: an unknown key removes nothing, and a repeated key's second delete finds nothing.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::delete_references_by_key(layer, keys);
        }
        self.write_transaction(|rows| {
            let mut removed = 0;
            for key in keys {
                removed += rows
                    .delete("unresolved_refs", &reference_key_rows(key))
                    .map_err(StoreError::Kit)?;
            }
            Ok(removed)
        })
    }
}
