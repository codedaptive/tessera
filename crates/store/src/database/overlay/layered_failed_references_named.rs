//! `LayeredStore::layered_failed_references_named`: the failed references with some name tails over a stack.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::reference_tail::reference_name_tail;

impl LayeredStore {
    /// The stack's failed references named by `tails` (`layered_failed_references_by_tail_unpaired`: every layer's,
    /// less what the layers above it hide), each paired with its from-node as the merged view answers it (one
    /// `nodes_by_ids` on the stack), so a base node the overlay replaced answers as the overlay's row and a base
    /// reference whose from-node only the overlay holds is paired with that node; a reference whose from-node the
    /// merged view lacks is left out.
    /// Ordered as `Store::failed_references_named`: by the name tail `park_references` stored, then row id.
    pub(super) fn layered_failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let references = self.layered_failed_references_by_tail_unpaired(tails)?;
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> =
            NodeReads::nodes_by_ids(self, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
        let mut pairs: Vec<(String, UnresolvedReference, Node)> = references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                let tail = reference_name_tail(&reference.reference_name, Some(reference.reference_kind.as_str()));
                Some((tail, reference, node))
            })
            .collect();
        pairs.sort_by(|a, b| (&a.0, a.1.row_id).cmp(&(&b.0, b.1.row_id)));
        Ok(pairs.into_iter().map(|(_, reference, node)| (reference, node)).collect())
    }
}
