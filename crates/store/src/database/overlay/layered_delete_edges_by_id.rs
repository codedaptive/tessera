//! `LayeredStore::layered_delete_edges_by_id`: delete edges from the merged view by layered row id.

use super::layered_edge_keys::layered_edge_keys;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeWrites;

impl LayeredStore {
    /// What `Store::delete_edges_by_id` does on one index, done to the merged view: each layered id becomes the key
    /// of the edge it names (`layered_edge_keys`; an unknown or hidden id drops out), and the keys are deleted
    /// (`EdgeWrites::delete_edges_by_key`: an overlay row deleted, a visible base edge hidden). Returns the edges
    /// removed: an unknown id removes nothing, and a repeated id counts once. The base is never written.
    pub(in crate::database) fn layered_delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        let keys = layered_edge_keys(self, &*self.write_shadow()?, edge_ids)?;
        EdgeWrites::delete_edges_by_key(self, &keys)
    }
}
