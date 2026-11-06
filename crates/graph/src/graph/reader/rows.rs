//! Row filters of the in-memory reader that need the graph: a filtered node list and the cross-file paths of a
//! file's edges.

use ::shared::EdgeKind;
use ::shared::Node;

use super::graph_reader::GraphReader;
use super::in_memory_graph::InMemoryGraph;
use super::sql_order::push_distinct;

/// The held nodes `keep` accepts, in the order held.
pub(super) fn nodes_where(graph: &InMemoryGraph, keep: impl Fn(&Node) -> bool) -> Vec<Node> {
    graph.nodes.iter().filter(|n| keep(n)).cloned().collect()
}

/// Distinct files at the far end of the edges of `file_path`'s nodes, `contains` and the file itself left out:
/// the targets' files when `outgoing`, else the sources'. First seen over the file's nodes in `nodes_by_file`
/// order, each node's edges in reader order.
pub(super) fn cross_file_paths(
    graph: &InMemoryGraph,
    file_path: &str,
    outgoing: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    for node in graph.nodes_by_file(file_path) {
        let edges = if outgoing {
            graph.outgoing_edges(&node.id, &[])
        } else {
            graph.incoming_edges(&node.id, &[])
        };
        for edge in edges.iter().filter(|e| e.kind != EdgeKind::Contains) {
            let far = if outgoing { &edge.target } else { &edge.source };
            if let Some(far_node) = graph.nodes.iter().find(|n| &n.id == far) {
                if far_node.file_path != file_path {
                    push_distinct(&mut out, &far_node.file_path);
                }
            }
        }
    }
    out
}
