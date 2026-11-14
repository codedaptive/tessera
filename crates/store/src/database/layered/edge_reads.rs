//! `EdgeReads`: edge lookups by endpoint and by kind.

use ::shared::{Edge, EdgeKind};

use crate::database::base::store_error::StoreError;

/// The edge lookups readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis (crates/resolve/src/synthesis), graph's `StoreGraphReader`
/// (crates/graph/src/graph/store_reader) and tool-grep. On a single layer each method answers as the `Store`
/// method of the same name. On a `LayeredStore`, `edges_out_of` and `edges_into` answer ordered by (endpoint, kind),
/// ties base rows first and then overlay rows, each layer's rows in the order that layer answered; `edges_of_kind`
/// answers base rows then overlay rows, each in `edges.id` order.
pub trait EdgeReads {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order; `Store` answers as
    /// `Store::edges_of_kind`. `Store` and `LayeredStore` both implement it. The empty default is temporary
    /// (S-102): it stays until the test readers in crates/index and crates/tool-support carry the method, and the
    /// work order store-read-defaults-removal removes it.
    fn edges_of_kind(&self, _kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Ok(Vec::new())
    }
}
