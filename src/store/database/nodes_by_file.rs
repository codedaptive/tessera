//! `Store::nodes_by_file`: the nodes of one file.

use super::ascending::ascending;
use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use crate::shared::Node;
use crate::store::row::node_from_row;

impl Store {
    /// The nodes of the file at `file_path`, ordered by start line and id (the fork's `getNodesByFile`).
    pub fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        let predicate = text_eq("nodes", "file_path", file_path);
        let order = ascending("nodes", &["start_line", "id"]);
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
