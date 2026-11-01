//! `Store::nodes_by_name`: nodes with one exact name.

use super::ascending::ascending;
use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use crate::shared::Node;
use crate::store::row::node_from_row;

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
