//! `LayeredStore::clear_overlay`: empty the overlay and drop its pin, for a rebuild.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// `LayeredStore::clear_overlay_removing` with nothing removed: delete every row of the overlay's nodes, edges,
    /// references, files, BM25 counts, synthesis inputs, path tombstones, edge and reference overrides and segment
    /// vocabulary, and its pin, in one overlay write transaction: all of it or none. The layer kind stays, so the
    /// file is still an overlay, now unpinned, and reads are `StoreError::StaleLayer` until `write_batch_pinned` (or a
    /// `write_batch_with_metadata` carrying the pin) sets a pin. The base is not touched.
    pub fn clear_overlay(&self) -> Result<(), StoreError> {
        self.clear_overlay_removing(&[])
    }
}
