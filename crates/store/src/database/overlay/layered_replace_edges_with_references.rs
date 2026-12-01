//! `LayeredStore::layered_replace_edges_with_references`: turn merged-view edges back into pending references, by
//! layered row id.

use ::shared::UnresolvedReference;

use super::layered_edge_keys::layered_edge_keys;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;

impl LayeredStore {
    /// What `Store::replace_edges_with_references` does on one index, done to the merged view: each layered id
    /// becomes the key of the edge it names (`layered_edge_keys`; an unknown or hidden id drops out), then
    /// `ReferenceWrites::replace_edges_by_key_with_references` deletes those edges and stores `references` pending in
    /// the overlay, in one overlay transaction: if a reference cannot be stored, no edge goes. Returns the edges
    /// removed. The base is never written.
    pub(in crate::database) fn layered_replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        let keys = layered_edge_keys(self, &*self.write_shadow()?, edge_ids)?;
        ReferenceWrites::replace_edges_by_key_with_references(self, &keys, references)
    }
}
