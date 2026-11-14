use super::{fake_reads_tests::{edge, ids, node, Reads}, orphans_store_over};
use crate::orphans::{IncomingUse, OrphansStore};
use shared::EdgeKind;
use serde_json::json;
use std::collections::{BTreeSet, HashMap};

#[test]
fn incoming_uses_joins_nodes_filters_non_uses_and_preserves_fields() {
    let mut explicit = edge("src", "dst", EdgeKind::References);
    explicit.line = Some(16);
    explicit.metadata = Some(json!({"resolvedBy":"scope"}).as_object().unwrap().clone());
    // The source's span and columns differ from the target's (10-20, 2/9), so each field shows which end it came from.
    let mut src = node("src", "Caller", "function", "caller.rs");
    src.start_line = 30; src.end_line = 44; src.start_column = 4; src.end_column = 17;
    let reads = Reads { nodes: vec![src, node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Calls), explicit, edge("src", "dst", EdgeKind::Contains), edge("src", "dst", EdgeKind::Exports), edge("missing", "dst", EdgeKind::Calls), edge("src", "missing", EdgeKind::Calls)], ..Default::default() };
    let mut got = orphans_store_over(&reads).incoming_uses(&ids(&["dst", "missing"])).unwrap();
    got.sort_by(|a, b| a.kind.cmp(&b.kind));
    assert_eq!(got, vec![
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"calls".into(), line:30, metadata:None, source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"references".into(), line:16, metadata:Some(json!({"resolvedBy":"scope"}).as_object().unwrap().clone()), source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
    ]);
}

#[test]
fn parents_only_containment_edges_grouped_by_child() {
    let reads = Reads { edges: vec![edge("p", "c", EdgeKind::Contains), edge("q", "c", EdgeKind::Contains), edge("x", "c", EdgeKind::Calls), edge("p", "other", EdgeKind::Contains)], ..Default::default() };
    let mut got = orphans_store_over(&reads).parents(&ids(&["c", "absent"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("c".into(), ids(&["p", "q"]))]));
}

#[test]
fn conformances_only_implements_and_extends_grouped_by_source() {
    let reads = Reads { edges: vec![edge("s", "i", EdgeKind::Implements), edge("s", "e", EdgeKind::Extends), edge("s", "c", EdgeKind::Calls), edge("other", "i", EdgeKind::Implements)], ..Default::default() };
    let mut got = orphans_store_over(&reads).conformances(&ids(&["s", "absent"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("s".into(), ids(&["e", "i"]))]));
}

#[test]
fn member_names_join_targets_deduplicate_and_filter_edges() {
    let reads = Reads { nodes: vec![node("a", "run", "method", "a.rs"), node("b", "run", "method", "b.rs"), node("c", "skip", "method", "c.rs")], edges: vec![edge("s", "a", EdgeKind::Contains), edge("s", "b", EdgeKind::Contains), edge("s", "missing", EdgeKind::Contains), edge("s", "c", EdgeKind::Calls), edge("other", "c", EdgeKind::Contains)], ..Default::default() };
    assert_eq!(orphans_store_over(&reads).member_names(&ids(&["s", "absent"])).unwrap(), HashMap::from([("s".into(), BTreeSet::from(["run".into()]))]));
}
