//! `EdgeWrites`: deleting edges by key, and the edge-id watermark.

use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// The edge writes a writer makes: deleting edges by `EdgeKey`, and the watermark. A rowid is never used to name a row across
/// layers, so `Store::delete_edges_by_id` stays inherent on `Store`, outside this trait, and the overlay
/// write handle (`LayeredStore::into_store`) refuses it (`StoreError::RowIdOnOverlay`). On a single layer each method
/// answers as the `Store` method of the same name.
pub trait EdgeWrites {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError>;

    /// The highest edge id on the layer written: the rebind's watermark, answered per layer (design D3). It is a
    /// read, kept here rather than in `EdgeReads`, so `IndexRead` does not change.
    fn max_edge_id(&self) -> Result<i64, StoreError>;
}
