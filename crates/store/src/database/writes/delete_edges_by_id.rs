//! `Store::delete_edges_by_id`: remove edges by their row id.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_edge_rows::delete_edge_rows;

impl Store {
    /// Delete the edges whose row id (`ResolutionEdge::edge_id`) is in `edge_ids`, in one transaction (the fork's
    /// `deleteEdgesByIds`, the rebind's half of a re-resolution; `delete_edge_rows`). Returns the rows removed: an
    /// unknown id removes nothing, and a repeated id counts once. A rebind that puts each edge back as its
    /// reference uses `replace_edges_with_references`, which does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view, by the edges' keys, writing the overlay only
    /// (`LayeredStore::layered_delete_edges_by_id`).
    pub fn delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_delete_edges_by_id(edge_ids);
        }
        self.write_transaction(|rows| delete_edge_rows(rows, edge_ids))
    }
}
