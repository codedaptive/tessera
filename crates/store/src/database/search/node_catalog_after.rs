//! `Store::node_catalog_after`: the next page of the node catalog.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CatalogReads;
use crate::database::search::catalog_node::CatalogNode;
use crate::database::search::catalog_rows::catalog_rows;

impl Store {
    /// At most `limit` nodes with a `row_id` above `after_row_id`, in `row_id` order, each with only its catalog
    /// columns (`CatalogNode`). Start at 0 (every row id is positive) and pass the last `row_id` of each page to
    /// get the next; an empty page is the end. A keyset seek on the unique index on `row_id`, so each page costs its
    /// own rows whatever its position, and the whole catalog never sits in one allocation.
    ///
    /// The pages are separate reads, not one snapshot: a write committed between two pages shows in the later
    /// ones. A caller that needs one consistent catalog compares `Store::revision` before the first page and
    /// after the last, and reads again if it moved.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`CatalogReads for LayeredStore`).
    pub fn node_catalog_after(
        &self,
        after_row_id: i64,
        limit: usize,
    ) -> Result<Vec<CatalogNode>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CatalogReads::node_catalog_after(layer, after_row_id, limit);
        }
        let predicate =
            StoragePredicate::Gt(Column::new("nodes", "row_id"), TypedValue::Int(after_row_id));
        catalog_rows(self.rows().as_ref(), &predicate, Some(limit))
    }
}
