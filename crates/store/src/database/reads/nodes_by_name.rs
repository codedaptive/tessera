//! `Store::nodes_by_name`: nodes with one exact name.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

impl Store {
    /// The nodes named exactly `name`, ordered by file, start line and id (the fork's `getNodesByName`; seeks
    /// `idx_nodes_name`).
    pub fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        let predicate = text_eq("nodes", "name", name);
        let order = ascending("nodes", &["file_path", "start_line", "id"]);
        query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &order,
            None,
            node_from_row,
        )
    }
}
