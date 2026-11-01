//! `format_trail`: where to go next from one symbol.

use crate::shared::{Edge, Node};
use crate::tools::graph::synthesized_hop::describe_synthesized_hop;
use crate::tools::graph::traversal::{GraphTraverser, NodeEdge};
use crate::tools::project::IndexedProject;

/// How many callees and callers the trail names before `+N more`.
const TRAIL_CAP: usize = 12;

/// The fork's `formatTrail`: the node's direct callees and callers, each once and never the node itself, as
/// `<name> (<path>:<line>)`, a synthesized hop tagged `[dynamic: <summary> @<wiring site>]`; at most 12 a side.
/// Empty when it has neither; otherwise a blank line, the trail's heading, and a `**Calls →**` and/or
/// `**Called by ←**` line.
pub fn format_trail(project: &IndexedProject, node: &Node) -> String {
    let traverser = GraphTraverser::new(project.graph());
    let callees = distinct(node, traverser.get_callees(&node.id, 1));
    let callers = distinct(node, traverser.get_callers(&node.id, 1));
    if callees.is_empty() && callers.is_empty() {
        return String::new();
    }
    let mut lines = vec![
        String::new(),
        "**Trail — codegraph_node any of these to follow it (no Read needed)**".to_string(),
    ];
    for (label, side) in [("**Calls →**", &callees), ("**Called by ←**", &callers)] {
        if side.is_empty() {
            continue;
        }
        let shown: Vec<String> = side.iter().take(TRAIL_CAP).map(entry).collect();
        let more = if side.len() > TRAIL_CAP {
            format!(", +{} more", side.len() - TRAIL_CAP)
        } else {
            String::new()
        };
        lines.push(format!("{label} {}{more}", shown.join(", ")));
    }
    lines.join("\n")
}

/// `reached` without `node` and without repeats, in order.
fn distinct(node: &Node, reached: Vec<NodeEdge>) -> Vec<NodeEdge> {
    let mut seen = std::collections::HashSet::from([node.id.clone()]);
    reached
        .into_iter()
        .filter(|e| seen.insert(e.node.id.clone()))
        .collect()
}

/// One trail entry.
fn entry(reached: &NodeEdge) -> String {
    let base = format!(
        "{} ({}:{})",
        reached.node.name, reached.node.file_path, reached.node.start_line
    );
    match synthesized_note(&reached.edge) {
        Some(note) => format!("{base} [{note}]"),
        None => base,
    }
}

/// The fork's `synthEdgeNote` with no session focus: `dynamic: <summary>`, with ` @<wiring site>` when recorded.
fn synthesized_note(edge: &Edge) -> Option<String> {
    let hop = describe_synthesized_hop(Some(edge))?;
    let at = hop
        .registered_at
        .map(|at| format!(" @{at}"))
        .unwrap_or_default();
    Some(format!("dynamic: {}{at}", hop.summary))
}
