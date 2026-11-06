//! `Store::nodes_by_file`: the nodes of one file.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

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
