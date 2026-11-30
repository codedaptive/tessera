//! `Store::nodes_by_lower_name`: nodes by name, ignoring ASCII case.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

impl Store {
    /// The nodes whose name equals `name` with ASCII letters lowered on both sides (the fork's `getNodesByLowerName`,
    /// whose SQLite `lower()` folds ASCII only; ruling S-4). Seeks the store-written `name_lower` column; ordered by
    /// file, start line and id.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_lower_name(layer, name);
        }
        let predicate = text_eq("nodes", "name_lower", &name.to_ascii_lowercase());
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
