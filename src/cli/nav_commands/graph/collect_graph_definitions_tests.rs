//! The fork's collection (`codegraph.ts:2465-2476`, `2601-2610`): per definition, the union over its overloads of
//! `getCallers(id)` / `getCallees(id)` (depth 1) or `getImpactRadius(id, depth)`, nodes keyed by id and edges by
//! `source->target:kind` as a JavaScript `Map` keeps them (first position, last value); and the union across
//! definitions.

use super::collect_graph_definitions;
use crate::shared::{Edge, Node};
use crate::tools::project::test_project::TestProject;
use serde_json::json;

fn node(id: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id.trim_end_matches(char::is_numeric), "qualifiedName": id,
        "filePath": path, "language": "typescript", "startLine": 1, "endLine": 1, "startColumn": 0, "endColumn": 0,
        "updatedAt": 0,
    }))
    .unwrap()
}

fn edge(source: &str, target: &str, kind: &str, line: u32) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind, "line": line})).unwrap()
}

/// `t1` and `t2` (one file), `u`, callers `a` and `b`, and a chain `c0 <- c1 <- c2 <- c3`.
fn project() -> TestProject {
    let nodes: Vec<Node> = [("t1", "t.ts"), ("t2", "t.ts"), ("u", "u.ts"), ("a", "a.ts"), ("b", "b.ts")]
        .iter()
        .map(|(id, path)| node(id, path))
        .chain((0..4).map(|i| node(&format!("c{i}"), "c.ts")))
        .collect();
    let edges = vec![
        edge("a", "t1", "calls", 1),
        edge("a", "t1", "calls", 2),
        edge("b", "t1", "calls", 3),
        edge("b", "t1", "references", 4),
        edge("a", "t2", "calls", 5),
        edge("a", "u", "calls", 6),
        edge("c1", "c0", "calls", 1),
        edge("c2", "c1", "calls", 2),
        edge("c3", "c2", "calls", 3),
    ];
    TestProject::with_rows("nav-collect", &nodes, &edges, &[], false)
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

fn keys(edges: &[Edge]) -> Vec<String> {
    edges.iter().map(|e| format!("{}->{}:{}", e.source, e.target, e.kind)).collect()
}

#[test]
fn callers_are_collected_per_definition_over_its_overloads_and_in_a_union() {
    let p = project();
    let project = p.open();
    let groups = vec![vec![node("t1", "t.ts"), node("t2", "t.ts")], vec![node("u", "u.ts")]];
    let (collected, union) = collect_graph_definitions(&project, groups, "callers", 20.0);
    assert_eq!(collected.len(), 2);
    assert_eq!(ids(&collected[0].group), ["t1", "t2"]);
    assert_eq!(ids(&collected[0].nodes), ["a", "b"]);
    assert_eq!(keys(&collected[0].edges), ["a->t1:calls", "b->t1:calls", "a->t2:calls"]);
    assert_eq!(ids(&collected[1].nodes), ["a"]);
    assert_eq!(keys(&collected[1].edges), ["a->u:calls"]);
    assert_eq!(ids(&union.nodes), ["a", "b"]);
    assert_eq!(keys(&union.edges), ["a->t1:calls", "b->t1:calls", "a->t2:calls", "a->u:calls"]);
    project.close().unwrap();
}

#[test]
fn callees_are_collected_at_depth_one_whatever_the_limit() {
    let p = project();
    let project = p.open();
    for limit in [20.0, 0.0, -1.0, f64::NAN] {
        let (collected, _) = collect_graph_definitions(&project, vec![vec![node("a", "a.ts")]], "callees", limit);
        assert_eq!(ids(&collected[0].nodes), ["t1", "t2", "u"], "{limit}: the limit cuts at output, not here");
    }
    let (chain, _) = collect_graph_definitions(&project, vec![vec![node("c3", "c.ts")]], "callees", 20.0);
    assert_eq!(ids(&chain[0].nodes), ["c2"]);
    project.close().unwrap();
}

#[test]
fn impact_walks_to_the_depth_and_nan_has_no_limit() {
    let p = project();
    let project = p.open();
    for (depth, expected) in [(1.0, vec!["c0", "c1"]), (2.0, vec!["c0", "c1", "c2"]), (f64::NAN, vec!["c0", "c1", "c2", "c3"])] {
        let (collected, union) = collect_graph_definitions(&project, vec![vec![node("c0", "c.ts")]], "impact", depth);
        assert_eq!(ids(&collected[0].nodes), expected, "{depth}");
        assert_eq!(collected[0].edges.len(), expected.len() - 1, "{depth}");
        assert_eq!(ids(&union.nodes), expected, "{depth}");
    }
    project.close().unwrap();
}

#[test]
fn parallel_edges_of_one_kind_are_one_entry_holding_the_last_seen() {
    let p = project();
    let project = p.open();
    let (collected, _) = collect_graph_definitions(&project, vec![vec![node("t1", "t.ts"), node("t2", "t.ts")]], "impact", 1.0);
    assert_eq!(ids(&collected[0].nodes), ["t1", "a", "b", "t2"]);
    let keys = keys(&collected[0].edges);
    assert_eq!(keys.iter().filter(|k| *k == "a->t1:calls").count(), 1, "{keys:?}");
    assert_eq!(keys.len(), 4, "{keys:?}");
    let kept = collected[0].edges.iter().find(|e| e.source == "a" && e.target == "t1").unwrap();
    assert_eq!(kept.line, Some(2), "a Map keeps the key's first position and its last value");
    project.close().unwrap();
}
