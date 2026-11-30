//! `Store::nodes_by_file`: the nodes of one file.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::NodeReads;
use crate::row::node_from_row;

impl Store {
    /// The nodes of the file at `file_path`, ordered by start line and id (the fork's `getNodesByFile`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_file(layer, file_path);
        }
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
