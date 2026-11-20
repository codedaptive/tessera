//! `LayeredStore::failed_references_with_full_name`: the failed references with some full names over a stack.

use std::collections::{BTreeSet, HashMap, HashSet};

use ::shared::{Node, UnresolvedReference};

use super::encode::encode;
use super::every_reference_kind::every_reference_kind;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::reference_tail::reference_name_tail;

impl LayeredStore {
    /// The base's failed references whose `reference_name` is exactly one of `names` that the overlay does not hide
    /// (row ids unchanged), and the overlay's, whether or not their from-node is in the overlay, with layered row ids
    /// as `references_from` maps them. Every reference is paired with its from-node as the merged view answers it
    /// (one `nodes_by_ids` on the stack), so a base node the overlay replaced answers as the overlay's row; a
    /// reference whose from-node the merged view lacks is left out. Ordered as `Store::failed_references_with_full_name`:
    /// by reference name, then row id (not by tail). No names give no rows and run no query.
    ///
    /// The base is a `dyn OverlayBase`, whose only failed-reference read by name is the tail-keyed
    /// `failed_references_named`, so the base's part asks it for every tail a name can be parked under:
    /// `park_references` stores `reference_name_tail(reference_name, Some(kind))`, so each kind's tail plus the
    /// kindless one cover every failed base row with that name; the rows whose name is not exactly one of `names` are
    /// dropped. Known limit: that read pairs on the base's nodes, so a base failed reference whose from-node only the
    /// overlay holds is left out (a single index returns it).
    pub fn failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let shadow = self.shadowed_reads()?;
        let wanted: HashSet<&str> = names.iter().copied().collect();
        let kinds = every_reference_kind();
        let tails: BTreeSet<String> = names
            .iter()
            .flat_map(|name| {
                kinds
                    .iter()
                    .map(|kind| reference_name_tail(name, Some(kind.as_str())))
                    .chain([reference_name_tail(name, None)])
            })
            .collect();
        let tails: Vec<&str> = tails.iter().map(String::as_str).collect();
        let mut references: Vec<UnresolvedReference> = self
            .base
            .failed_references_named(&tails)?
            .into_iter()
            .map(|(reference, _)| reference)
            .filter(|reference| wanted.contains(reference.reference_name.as_str()))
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
