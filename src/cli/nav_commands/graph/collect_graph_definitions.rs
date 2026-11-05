//! CLI aggregation of owner traversal results, preserving JavaScript Map order.

use super::CollectedDefinition;
use crate::shared::{Edge, Node};
use crate::tools::graph::traversal::GraphTraverser;
use crate::tools::project::IndexedProject;

/// Collects each definition separately and their union without changing owner traversal.
pub(super) fn collect_graph_definitions(
    project: &IndexedProject,
    groups: Vec<Vec<Node>>,
    command: &str,
    number: f64,
) -> (Vec<CollectedDefinition>, CollectedDefinition) {
    let traverser = GraphTraverser::new(project.graph());
    let mut collected = Vec::new();
    let mut union = CollectedDefinition::default();
    for group in groups {
        let mut entry = CollectedDefinition::default();
        for target in &group {
            if command == "impact" {
                // NaN disables the fork's depth comparison; the owner represents that with u32::MAX.
                let impact = traverser.get_impact_radius(
                    &target.id,
                    number.to_string().parse::<u32>().unwrap_or(u32::MAX),
                );
                merge(&mut entry, impact.nodes(), &impact.edges);
                continue;
            }
            let connections = match command {
                "callers" => traverser.get_callers(&target.id, 1),
                _ => traverser.get_callees(&target.id, 1),
            };
            for connection in connections {
                merge(&mut entry, &[connection.node], &[connection.edge]);
            }
        }
        merge(&mut union, &entry.nodes, &entry.edges);
        entry.group = group;
        collected.push(entry);
    }
    (collected, union)
}

fn merge(into: &mut CollectedDefinition, nodes: &[Node], edges: &[Edge]) {
    for node in nodes {
        match into.nodes.iter_mut().find(|kept| kept.id == node.id) {
            Some(kept) => *kept = node.clone(),
            None => into.nodes.push(node.clone()),
        }
    }
    for edge in edges {
        match into.edges.iter_mut().find(|kept| {
            kept.source == edge.source && kept.target == edge.target && kept.kind == edge.kind
        }) {
            Some(kept) => *kept = edge.clone(),
            None => into.edges.push(edge.clone()),
        }
    }
}
