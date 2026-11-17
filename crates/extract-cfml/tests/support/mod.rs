use shared::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind};

pub fn node(result: &ExtractionResult, kind: NodeKind, name: &str, qualified: &str) {
    assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified),
        "missing {kind:?} {name} ({qualified}): {:?}", result.nodes);
}

pub fn reference(result: &ExtractionResult, kind: EdgeKind, name: &str, line: u32, from: &str) {
    assert!(result.unresolved_references.iter().any(|r| {
        r.reference_kind == ReferenceKind::Edge(kind) && r.reference_name == name && r.line == line
            && result.nodes.iter().any(|n| n.id == r.from_node_id && n.qualified_name == from)
    }), "missing {kind:?} {name} at {line} from {from}: {:?}", result.unresolved_references);
}
