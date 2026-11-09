//! Store-backed fixtures for interface tests (4fdda779, callback-synthesizer.ts:1740-1881).

use super::interface_override_edges;
use ::resolve_base::context::MemoryContext;
use crate::synthesis::StoreSynthesisGraph;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store::StoreBatch;

pub(super) fn n(id: &str, kind: NodeKind, name: &str, line: u32) -> Node {
    node(
        id,
        kind,
        name,
        id,
        &format!("{id}.swift"),
        Language::Swift,
        line,
    )
}

pub(super) fn e(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

pub(super) fn run(nodes: &[Node], edges: &[Edge]) -> Vec<Edge> {
    let temp = TempStore::new("interface-pass");
    temp.store
        .write_batch(&StoreBatch {
            nodes,
            edges,
            ..StoreBatch::default()
        })
        .unwrap();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let result = interface_override_edges(&graph, &MemoryContext::default());
    assert!(graph.take_error().is_none());
    result
}
