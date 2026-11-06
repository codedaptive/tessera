//! CLI aggregation of call-site and impact results, preserving JavaScript Map order.

use super::CollectedDefinition;
use ::shared::Edge;
use ::shared::Node;
use ::graph::graph::traversal::CallSiteDirection;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::project::IndexedProject;

/// Collects call-site rows or impact traversal for each definition and their union.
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
                merge(&mut entry, impact.nodes(), &impact.edges, command);
                continue;
            }
            for row in traverser.get_call_sites(
                &target.id,
                match command {
                    "callers" => CallSiteDirection::Callers,
                    _ => CallSiteDirection::Callees,
                },
            ) {
                if row.recursive {
                    entry.recursive.insert(row.node.id.clone());
                }
                merge(&mut entry, &[row.node], &row.edges, command);
            }
        }
        merge(&mut union, &entry.nodes, &entry.edges, command);
        union.recursive.extend(entry.recursive.iter().cloned());
        entry.group = group;
        collected.push(entry);
    }
    (collected, union)
}

fn merge(into: &mut CollectedDefinition, nodes: &[Node], edges: &[Edge], command: &str) {
    for node in nodes {
        match into.nodes.iter_mut().find(|kept| kept.id == node.id) {
            Some(kept) => *kept = node.clone(),
            None => into.nodes.push(node.clone()),
        }
    }
    // Call-site rows retain distinct locations; impact aggregates by endpoints and kind.
    for edge in edges {
        match into.edges.iter_mut().find(|kept| {
            kept.source == edge.source
                && kept.target == edge.target
                && kept.kind == edge.kind
                && (command == "impact" || (kept.line == edge.line && kept.column == edge.column))
        }) {
            Some(kept) => *kept = edge.clone(),
            None => into.edges.push(edge.clone()),
        }
    }
}
