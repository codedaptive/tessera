//! `Store::delete_edges_by_id`: remove edges by their row id.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_edge_rows::delete_edge_rows;

impl Store {
    /// Delete the edges whose row id (`ResolutionEdge::edge_id`) is in `edge_ids`, in one transaction (the fork's
    /// `deleteEdgesByIds`, the rebind's half of a re-resolution; `delete_edge_rows`). Returns the rows removed: an
    /// unknown id removes nothing, and a repeated id counts once. A rebind that puts each edge back as its
    /// reference uses `replace_edges_with_references`, which does both in one transaction.
    /// An overlay write handle (`LayeredStore::into_store`) refuses it (`StoreError::RowIdOnOverlay`) before any
    /// write: a base row id is never written into an overlay.
    pub fn delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        if self.layer.is_some() {
            return Err(StoreError::RowIdOnOverlay { call: "delete_edges_by_id" });
        }
        self.write_transaction(|rows| delete_edge_rows(rows, edge_ids))
    }
}
