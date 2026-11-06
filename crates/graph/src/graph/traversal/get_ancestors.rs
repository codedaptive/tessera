//! `GraphTraverser::get_ancestors`: the containment chain above a node.

use std::collections::HashSet;

use ::shared::EdgeKind;
use ::shared::Node;

use super::graph_traverser::GraphTraverser;

impl GraphTraverser<'_> {
    /// The containers of `node_id`, its immediate parent first, up to the root. A node has at most one container
    /// as a rule; where it has several, the first `contains` edge in edge order is followed. A cycle ends the walk.
    pub fn get_ancestors(&self, node_id: &str) -> Vec<Node> {
        let mut ancestors = Vec::new();
        let mut visited = HashSet::new();
        let mut current = node_id.to_string();
        while visited.insert(current.clone()) {
            let containing = self.reader.incoming_edges(&current, &[EdgeKind::Contains]);
            let Some(first) = containing.first() else {
                break;
            };
            let Some(parent) = self.reader.node_by_id(&first.source) else {
                break;
            };
            current = parent.id.clone();
            ancestors.push(parent);
        }
        ancestors
    }
}
