//! `Store::node_catalog_after`: the next page of the node catalog.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::search::catalog_node::CatalogNode;
use crate::store::database::search::catalog_rows::catalog_rows;

impl Store {
    /// At most `limit` nodes with a `row_id` above `after_row_id`, in `row_id` order, each with only its catalog
    /// columns (`CatalogNode`). Start at 0 (every row id is positive) and pass the last `row_id` of each page to
    /// get the next; an empty page is the end. A keyset seek on SQLite's row key, so each page costs its own rows
    /// whatever its position, and the whole catalog never sits in one allocation.
    ///
    /// The pages are separate reads, not one snapshot: a write committed between two pages shows in the later
    /// ones. A caller that needs one consistent catalog compares `Store::revision` before the first page and
    /// after the last, and reads again if it moved.
    pub fn node_catalog_after(
        &self,
        after_row_id: i64,
        limit: usize,
    ) -> Result<Vec<CatalogNode>, StoreError> {
        let predicate =
            StoragePredicate::Gt(Column::new("nodes", "rowid"), TypedValue::Int(after_row_id));
        catalog_rows(self.rows().as_ref(), &predicate, Some(limit))
    }
}
