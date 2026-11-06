//! `Store::node_by_id`: one node by its id.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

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
