//! `Store::node_catalog_of_file`: the node catalog of one file.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::database::search::catalog_node::CatalogNode;
use crate::database::search::catalog_rows::catalog_rows;

impl Store {
    /// The nodes of the file at `file_path`, in `row_id` order, each with only its catalog columns: the rows a
    /// search index replaces when that file is indexed again. Empty for a path with no nodes.
    pub fn node_catalog_of_file(&self, file_path: &str) -> Result<Vec<CatalogNode>, StoreError> {
        let predicate = text_eq("nodes", "file_path", file_path);
        catalog_rows(self.rows().as_ref(), &predicate, None)
    }
}
