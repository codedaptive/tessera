//! `Store::nodes_by_kind`: every node of one kind.

use ::shared::Node;
use ::shared::NodeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::NodeReads;
use crate::row::node_from_row;

impl Store {
    /// Every node of `kind`, ordered by file, start line and id, ascending and byte-wise, with no limit (the fork's
    /// `getNodesByKind`; seeks `idx_nodes_kind`, which already holds that order).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_kind(layer, kind);
        }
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
