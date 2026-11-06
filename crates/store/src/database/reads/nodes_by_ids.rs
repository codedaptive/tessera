//! `Store::nodes_by_ids`: the nodes with any of many ids.

use crate::shared::Node;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::query::text_in_chunks::text_in_chunks;
use crate::store::row::node_from_row;

impl Store {
    /// The stored nodes among `ids`, each once, in no particular order; an id with no node is left out (the fork's
    /// `getNodesByIds`). One query per `IN_CHUNK` ids.
    pub fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        let mut nodes = Vec::new();
        for predicate in text_in_chunks("nodes", "id", ids) {
            nodes.extend(query_mapped(
                self.rows().as_ref(),
                "nodes",
                Some(&predicate),
                &[],
                None,
                node_from_row,
            )?);
        }
        Ok(nodes)
    }
}
