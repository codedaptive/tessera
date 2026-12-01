//! `Store::replace_edges_with_references`: turn resolution edges back into pending references, in one transaction.

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_edge_rows::delete_edge_rows;
use crate::database::writes::reference_values::reference_values;

impl Store {
    /// Delete the edges whose row id is in `edge_ids` (as `delete_edges_by_id`), then store `references` as pending
    /// (as `write_batch` stores references; their `row_id` is ignored), in one transaction: the fork's
    /// `replaceResolutionEdgesWithUnresolvedRefs`, which `resurrectStaleResolutionEdges` calls with the edges
    /// `resolution_edges_by_target_name` read. If a reference cannot be stored, no edge is deleted. Returns the
    /// edges removed.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view, by the edges' keys, writing the overlay only
    /// (`LayeredStore::layered_replace_edges_with_references`).
    pub fn replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_replace_edges_with_references(edge_ids, references);
        }
        self.write_transaction(|rows| {
            let removed = delete_edge_rows(rows, edge_ids)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?)
                    .map_err(StoreError::Kit)?;
            }
            Ok(removed)
        })
    }
}
