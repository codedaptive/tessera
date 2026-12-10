//! `LayeredStore::layered_failed_references_with_full_name`: the failed references with some full names over a stack.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;

impl LayeredStore {
    /// The base's failed references with a full name in `names` that the overlay does not hide (row ids unchanged),
    /// and the overlay's, by full name and whether or not their from-node is in the overlay (a base reference parked
    /// through the layer is written into the overlay), with layered row ids as `references_from` maps them. Every
    /// reference is paired with its from-node as the merged view answers it (one `nodes_by_ids` on the stack), so a
    /// base node the overlay replaced answers as the overlay's row; a reference whose from-node the merged view lacks
    /// is left out.
    /// Known limit: the base's part comes from the base's own `failed_references_with_full_name`, which pairs on the
    /// base's nodes, so a base failed reference whose from-node only the overlay holds is left out (a single index
    /// returns it).
    /// Ordered as `Store::failed_references_with_full_name`: by reference name, then row id.
    pub(in crate::database) fn layered_failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .base
            .failed_references_with_full_name(names)?
            .into_iter()
            .map(|(reference, _)| reference)
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.failed_references_by_full_name(names)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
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
