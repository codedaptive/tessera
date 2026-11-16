//! Store-backed fixtures for interface tests (4fdda779, callback-synthesizer.ts:1740-1881).

use ::resolve_base::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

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
