//! `EdgeWrites for Store`: the edge writes on a single layer.

use super::edge_writes::EdgeWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// Each method calls the inherent method of the same name.
impl EdgeWrites for Store {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError> {
        Store::delete_edges_by_key(self, keys)
    }

    fn max_edge_id(&self) -> Result<i64, StoreError> {
        Store::max_edge_id(self)
    }
}
