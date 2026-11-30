//! `Store::delete_edges_by_key`: remove edges named by their unique key.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeWrites;
use crate::database::keys::EdgeKey;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;

impl Store {
    /// Delete the `edges` row each of `keys` names, in one transaction; the key-named twin of `delete_edges_by_id`.
    /// Returns the number of rows removed: an unknown key removes nothing, and a repeated key counts once.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`EdgeWrites for LayeredStore`).
    pub fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeWrites::delete_edges_by_key(layer, keys);
        }
        self.write_transaction(|rows| delete_edge_rows_by_key(rows, keys))
    }
}
