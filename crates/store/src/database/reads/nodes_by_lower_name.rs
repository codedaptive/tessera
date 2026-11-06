//! `Store::nodes_by_lower_name`: nodes by name, ignoring ASCII case.

use crate::shared::Node;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::query::text_eq::text_eq;
use crate::store::row::node_from_row;

impl Store {
    /// The nodes whose name equals `name` with ASCII letters lowered on both sides (the fork's `getNodesByLowerName`,
    /// whose SQLite `lower()` folds ASCII only; ruling S-4). Seeks the store-written `name_lower` column; ordered by
    /// file, start line and id.
    pub fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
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
