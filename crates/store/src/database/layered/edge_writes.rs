//! `EdgeWrites`: deleting edges by key, and the edge-id watermark.

use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// The edge writes a writer makes: deleting edges by `EdgeKey`, and the watermark. `Store::delete_edges_by_id`, which
/// names edges by row id, is inherent on `Store`, outside this trait. On a single layer each method answers as the
/// `Store` method of the same name.
pub trait EdgeWrites {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError>;

    /// The highest edge id: the rebind's watermark. On a stack it is a layered id, in the id space the
    /// resolution-edge reads hand out. It is a read, kept here rather than in `EdgeReads`, so `IndexRead` does not
    /// change.
    fn max_edge_id(&self) -> Result<i64, StoreError>;
}
