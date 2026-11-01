//! `Store::nodes_by_kind`: every node of one kind.

use super::ascending::ascending;
use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use crate::shared::{Node, NodeKind};
use crate::store::row::node_from_row;

impl Store {
    /// Every node of `kind`, ordered by file, start line and id, ascending and byte-wise, with no limit (the fork's
    /// `getNodesByKind`; seeks `idx_nodes_kind`, which already holds that order).
    pub fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        let predicate = text_eq("nodes", "kind", kind.as_str());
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
