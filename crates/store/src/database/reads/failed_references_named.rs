//! `Store::failed_references_named`: the failed references with some name tails, each with its from-node.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// The failed references `failed_references_by_tail` answers for `tails`, in its order (name tail, then row id),
    /// each paired with its stored from-node; a reference whose from-node is not stored is left out (the fork's
    /// `failedRefsNamed`, an inner join of `unresolved_refs` on `nodes`; the fork has no ORDER BY, its caller sorts).
    /// One `nodes_by_ids` for the from-nodes. No tails give no rows.
    pub fn failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let references = self.failed_references_by_tail(tails)?;
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> = self
            .nodes_by_ids(&from_ids)?
            .into_iter()
            .map(|node| (node.id.clone(), node))
            .collect();
        Ok(references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                Some((reference, node))
            })
            .collect())
    }
}
