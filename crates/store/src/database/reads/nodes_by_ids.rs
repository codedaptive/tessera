//! `Store::nodes_by_ids`: the nodes with any of many ids.

use ::shared::Node;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::node_from_row;

impl Store {
    /// The stored nodes among `ids`, each once, in no particular order; an id with no node is left out (the fork's
    /// `getNodesByIds`). One query per `IN_CHUNK` ids.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_ids(layer, ids);
        }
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
