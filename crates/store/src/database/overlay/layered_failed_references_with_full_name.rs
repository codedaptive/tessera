//! `LayeredStore::layered_failed_references_with_full_name`: the failed references with some full names over a stack.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;

impl LayeredStore {
    /// The stack's failed references with a full name in `names` (`layered_failed_references_by_full_name_unpaired`:
    /// every layer's, less what the layers above it hide), each paired with its from-node as the merged view answers
    /// it (one `nodes_by_ids` on the stack), so a base node the overlay replaced answers as the overlay's row and a
    /// base reference whose from-node only the overlay holds is paired with that node; a reference whose from-node
    /// the merged view lacks is left out.
    /// Ordered as `Store::failed_references_with_full_name`: by reference name, then row id.
    pub(in crate::database) fn layered_failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let references = self.layered_failed_references_by_full_name_unpaired(names)?;
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> =
            NodeReads::nodes_by_ids(self, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
        let mut pairs: Vec<(UnresolvedReference, Node)> = references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                Some((reference, node))
            })
            .collect();
        pairs.sort_by(|a, b| (&a.0.reference_name, a.0.row_id).cmp(&(&b.0.reference_name, b.0.row_id)));
        Ok(pairs)
    }
}
