//! `EdgeWrites for LayeredStore`: the edge writes over a stack.

use super::delete_merged_edges::delete_merged_edges;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::layered::EdgeWrites;

/// Writes do not check the pin (`write_shadow`).
impl EdgeWrites for LayeredStore {
    /// The keys deleted from the merged view in one overlay transaction (`delete_merged_edges`): overlay rows
    /// deleted, visible base edges hidden by `edge_overrides`. Returns the merged edges that went.
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| delete_merged_edges(rows, &*self.base, &shadow, keys))
    }

    /// The overlay's own highest edge id: the watermark is per layer (design D3), so a rebind compares it with the
    /// edge ids of the layer it writes.
    fn max_edge_id(&self) -> Result<i64, StoreError> {
        self.overlay.max_edge_id()
    }
}
