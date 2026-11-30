//! `Store::nodes_by_qualified_name`: nodes with one exact qualified name.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::NodeReads;
use crate::row::node_from_row;

impl Store {
    /// The nodes whose qualified name is exactly `qualified_name`, ordered by file, start line and id (the fork's
    /// `getNodesByQualifiedNameExact`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`NodeReads for LayeredStore`).
    pub fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_qualified_name(layer, qualified_name);
        }
        let predicate = text_eq("nodes", "qualified_name", qualified_name);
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
