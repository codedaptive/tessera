//! `ShadowedReads`: what an overlay hides in its base.

use std::collections::{BTreeSet, HashMap, HashSet};

use ::shared::{Edge, Node, UnresolvedReference};

use crate::database::keys::{EdgeKey, ReferenceKey};

/// The base rows one overlay hides, so a merged read can drop them from the base's answer. A single index's file
/// delete removes the file's nodes, every edge from or to them, the references from them and the file's BM25 counts
/// (`delete_rows_of_file`); a shadowed path hides the same in the base. Its parts:
/// - `paths`: the overlay's files and tombstones (`shadowed_paths`);
/// - `nodes`: the base's nodes at those paths, as the base answers them;
/// - `edge_overrides`: the base edge keys the overlay's `edge_overrides` hide;
/// - `reference_overrides`: the base reference keys the overlay's `reference_overrides` hide;
/// - `in_place`: the overlay rows that replace overridden base rows in place (`in_place_references`).
///
/// An overlay is a few files, so the set is small. Made by `LayeredStore::shadowed_reads`.
pub(in crate::database) struct ShadowedReads {
    paths: BTreeSet<String>,
    nodes: Vec<Node>,
    node_ids: HashSet<String>,
    edge_overrides: HashSet<EdgeKey>,
    reference_overrides: HashSet<ReferenceKey>,
    in_place: HashMap<i64, i64>,
}

impl ShadowedReads {
    /// The set hiding `paths`, the base `nodes` at them, and the overridden edge and reference keys.
    pub(in crate::database) fn new(
        paths: BTreeSet<String>,
        nodes: Vec<Node>,
        edge_overrides: HashSet<EdgeKey>,
        reference_overrides: HashSet<ReferenceKey>,
    ) -> Self {
        let node_ids = nodes.iter().map(|node| node.id.clone()).collect();
        ShadowedReads { paths, nodes, node_ids, edge_overrides, reference_overrides, in_place: HashMap::new() }
    }

    /// This set with `in_place`: the overlay row id of each overlay reference that answers at a base reference's
    /// position, mapped to that base row's id.
    pub(in crate::database) fn with_in_place(self, in_place: HashMap<i64, i64>) -> Self {
        ShadowedReads { in_place, ..self }
    }

    /// The overlay references that answer in place of a base row: overlay row id to the base row's id.
    pub(in crate::database) fn in_place(&self) -> &HashMap<i64, i64> {
        &self.in_place
    }

    /// The shadowed paths, in path order.
    pub(in crate::database) fn paths(&self) -> &BTreeSet<String> {
        &self.paths
    }

    /// The hidden base nodes.
    pub(in crate::database) fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The overridden base edge keys.
    pub(in crate::database) fn edge_overrides(&self) -> &HashSet<EdgeKey> {
        &self.edge_overrides
    }

    /// The overridden base reference keys.
    pub(in crate::database) fn reference_overrides(&self) -> &HashSet<ReferenceKey> {
        &self.reference_overrides
    }

    /// Whether the base's rows at `path` are hidden.
    pub(in crate::database) fn hides_path(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    /// Whether the base node `id` is hidden.
    pub(in crate::database) fn hides_node(&self, id: &str) -> bool {
        self.node_ids.contains(id)
    }

    /// Whether the base edge is hidden: an endpoint is a hidden node, or its key is overridden.
    pub(in crate::database) fn hides_edge(&self, edge: &Edge) -> bool {
        self.hides_node(&edge.source)
            || self.hides_node(&edge.target)
            || self.edge_overrides.contains(&EdgeKey::from(edge))
    }

    /// Whether the base reference is hidden: it is from a hidden node, or its key is overridden.
    pub(in crate::database) fn hides_reference(&self, reference: &UnresolvedReference) -> bool {
        self.hides_node(&reference.from_node_id)
            || self.reference_overrides.contains(&ReferenceKey::from(reference))
    }
}
