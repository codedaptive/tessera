//! `EdgeReads`: edge lookups by endpoint and by kind.

use ::shared::{Edge, EdgeKind};

use crate::database::base::store_error::StoreError;

/// The edge lookups readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis (crates/resolve/src/synthesis), graph's `StoreGraphReader`
/// (crates/graph/src/graph/store_reader) and tool-grep. On a single layer each method answers as the `Store`
/// method of the same name.
pub trait EdgeReads {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order; `Store` answers as
    /// `Store::edges_of_kind`. The empty default is S-102's add step, kept only by test fakes that have no edges to
    /// scan. The ordered work order store-layered-store (R-24 step 3, S3) removes it and implements `edges_of_kind`
    /// on `LayeredStore`.
    fn edges_of_kind(&self, _kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Ok(Vec::new())
    }
}
