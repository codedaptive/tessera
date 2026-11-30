//! `Store::replace_edges_by_key_with_references`: turn edges named by key back into pending references, in one
//! transaction.

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::keys::EdgeKey;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::database::writes::reference_values::reference_values;

impl Store {
    /// Delete the edges `edge_keys` name (as `delete_edges_by_key`), then store `references` as pending (as
    /// `write_batch` stores references; their `row_id` is ignored), in one transaction; the key-named twin of
    /// `replace_edges_with_references`. If a reference cannot be stored, no edge is deleted. Returns the edges
    /// removed.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::replace_edges_by_key_with_references(layer, edge_keys, references);
        }
        self.write_transaction(|rows| {
            let removed = delete_edge_rows_by_key(rows, edge_keys)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?)
                    .map_err(StoreError::Kit)?;
            }
            Ok(removed)
        })
    }
}
