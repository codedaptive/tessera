//! Store-backed pass coverage (4fdda779, callback-synthesizer.ts:1805-1881).

use super::interface_fixture_tests::{e, n, run};
use ::shared::{EdgeKind, Language, NodeKind, Provenance};

#[test]
fn rit_class_struct_and_union_walk_in_that_order_and_use_base_to_impl_edges() {
    let mut nodes = vec![
        n("base", NodeKind::Interface, "Base", 1),
        n("bm", NodeKind::Method, "go", 3),
    ];
    let mut edges = vec![e("base", "bm", EdgeKind::Contains)];
    for (id, method, kind) in [
        ("z", "zm", NodeKind::Class),
        ("y", "ym", NodeKind::Struct),
        ("x", "xm", NodeKind::Union),
    ] {
        nodes.extend([n(id, kind, id, 1), n(method, NodeKind::Method, "go", 8)]);
        edges.extend([
            e(id, "base", EdgeKind::Implements),
            e(id, method, EdgeKind::Contains),
        ]);
    }
    for node in &mut nodes {
        node.language = Language::Rust;
    }
    let result = run(&nodes, &edges);
    assert_eq!(
        result
            .iter()
            .map(|edge| (edge.source.as_str(), edge.target.as_str()))
            .collect::<Vec<_>>(),
        [("bm", "zm"), ("bm", "ym"), ("bm", "xm")]
    );
    assert_eq!(result[0].kind, EdgeKind::Calls);
    assert_eq!(result[0].line, Some(3));
    assert_eq!(result[0].column, None);
    assert_eq!(result[0].provenance, Some(Provenance::Heuristic));
    assert_eq!(
        serde_json::to_string(result[0].metadata.as_ref().unwrap()).unwrap(),
        r#"{"synthesizedBy":"interface-impl","via":"go","registeredAt":"zm.swift:8"}"#
    );
}

#[test]
fn rit_swift_protocol_extensions_link_to_class_and_struct_implementors() {
    let nodes = [
        n("p", NodeKind::Interface, "Drawable", 1),
        n("ext", NodeKind::Class, "Drawable", 4),
        n("default", NodeKind::Method, "draw", 6),
        n("circle", NodeKind::Class, "Circle", 1),
        n("cm", NodeKind::Method, "draw", 2),
        n("square", NodeKind::Struct, "Square", 1),
        n("sm", NodeKind::Method, "draw", 2),
    ];
    let edges = [
        e("ext", "default", EdgeKind::Contains),
        e("circle", "cm", EdgeKind::Contains),
        e("square", "sm", EdgeKind::Contains),
        e("circle", "p", EdgeKind::Implements),
        e("square", "p", EdgeKind::Implements),
    ];
    let result = run(&nodes, &edges);
    assert_eq!(
        result
            .iter()
            .map(|edge| (edge.source.as_str(), edge.target.as_str()))
            .collect::<Vec<_>>(),
        [("default", "cm"), ("default", "sm")]
    );
}
