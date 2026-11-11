//! `EdgeReads`: edge lookups by endpoint.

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
}
