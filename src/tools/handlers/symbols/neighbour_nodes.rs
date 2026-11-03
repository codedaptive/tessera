//! Collect one distinct definition's immediate callers or callees, with relationship labels.

use super::{edge_label, NeighbourSide};
use crate::shared::Node;
use crate::tools::graph::traversal::GraphTraverser;
use crate::tools::project::IndexedProject;
use std::collections::{HashMap, HashSet};

/// Merge same-definition overloads in traversal order, one result per node id, retaining the first edge's
/// label. Read failures remain in the graph's error slot for `neighbour_answer` to report on this call.
pub(crate) fn neighbour_nodes(
    project: &IndexedProject,
    group: &[Node],
    side: NeighbourSide,
) -> (Vec<Node>, HashMap<String, String>) {
    let traverser = GraphTraverser::new(project.graph());
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    let mut labels = HashMap::new();
    for node in group {
        let reached = match side {
            NeighbourSide::Callers => traverser.get_callers(&node.id, 1),
            NeighbourSide::Callees => traverser.get_callees(&node.id, 1),
        };
        for hit in reached {
            if seen.insert(hit.node.id.clone()) {
                if let Some(label) = edge_label(&hit.edge) {
                    labels.insert(hit.node.id.clone(), label);
                }
                found.push(hit.node);
            }
        }
    }
    (found, labels)
}
