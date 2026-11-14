//! `EdgeReads for Store`: the edge lookups on a single layer.

use ::shared::{Edge, EdgeKind};

use super::edge_reads::EdgeReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// Each method calls the inherent method of the same name.
impl EdgeReads for Store {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_out(self, id, kinds)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_in(self, id, kinds)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_out_of(self, ids, kinds)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_into(self, ids, kinds)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_of_kind(self, kinds)
    }
}
