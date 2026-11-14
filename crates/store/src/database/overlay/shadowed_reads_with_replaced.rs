//! `ShadowedReads::with_replaced`.

use std::collections::HashSet;

use ::shared::Node;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// This set with `replaced`: base nodes whose id the overlay holds, each hiding its own base row only. A node
    /// the set already hides by its path stays hidden by its path (with its edges and references) and is left out.
    pub(in crate::database) fn with_replaced(self, replaced: Vec<Node>) -> Self {
        let replaced: Vec<Node> = replaced.into_iter().filter(|node| !self.node_ids.contains(&node.id)).collect();
        let replaced_ids: HashSet<String> = replaced.iter().map(|node| node.id.clone()).collect();
        ShadowedReads { replaced, replaced_ids, ..self }
    }
}
