//! `LayeredStore::layered_failed_references_named`: the failed references with some name tails over a stack.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::reference_tail::reference_name_tail;

impl LayeredStore {
    /// The base's failed references named by `tails` that the overlay does not hide (row ids unchanged), and the
    /// overlay's, by tail and whether or not their from-node is in the overlay (a base reference parked through the
    /// layer is written into the overlay), with layered row ids as `references_from` maps them. Every reference is
    /// paired with its from-node as the merged view answers it (one `nodes_by_ids` on the stack), so a base node the
    /// overlay replaced answers as the overlay's row; a reference whose from-node the merged view lacks is left out.
    /// Known limit: the base's part comes from the base's own `failed_references_named`, which pairs on the base's
    /// nodes, so a base failed reference whose from-node only the overlay holds is left out (a single index returns it).
    /// Ordered as `Store::failed_references_named`: by the name tail `park_references` stored, then row id.
    pub(super) fn layered_failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .base
            .failed_references_named(tails)?
            .into_iter()
            .map(|(reference, _)| reference)
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.failed_references_by_tail(tails)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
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
