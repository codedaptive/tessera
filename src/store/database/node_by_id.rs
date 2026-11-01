//! `Store::node_by_id`: one node by its id.

use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use crate::shared::Node;
use crate::store::row::node_from_row;

impl Store {
    /// The node with id `id`, or `None` (the fork's `getNodeById`; the primary key).
    pub fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        let predicate = text_eq("nodes", "id", id);
        let found = query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &[],
            Some(1),
            node_from_row,
        )?;
        Ok(found.into_iter().next())
    }
}
