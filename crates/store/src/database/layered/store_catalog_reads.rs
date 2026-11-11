//! `CatalogReads for Store`: the node catalog on a single layer.

use super::catalog_reads::CatalogReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::CatalogNode;

/// Calls the inherent method of the same name.
impl CatalogReads for Store {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        Store::node_catalog_after(self, after_row_id, limit)
    }
}
