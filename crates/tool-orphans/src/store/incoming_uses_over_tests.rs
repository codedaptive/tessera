use super::fake_reads_tests::{edge, ids, node, Reads};
use super::incoming_uses_over::incoming_uses_over;
use crate::orphans::IncomingUse;
use shared::EdgeKind;

#[test]
fn an_edge_with_no_line_takes_its_source_start_line() {
    let mut src = node("src", "Caller", "function", "caller.rs");
    src.start_line = 30; src.end_line = 44; src.start_column = 4; src.end_column = 17;
    let reads = Reads { nodes: vec![src, node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Calls)], ..Default::default() };
    assert_eq!(incoming_uses_over(&reads, &ids(&["dst"])).unwrap(), vec![
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"calls".into(), line:30, metadata:None, source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
    ]);
}

#[test]
fn an_edge_line_is_kept_over_the_source_start() {
    let mut used = edge("src", "dst", EdgeKind::References);
    used.line = Some(12);
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs"), node("dst", "Target", "class", "target.rs")], edges: vec![used], ..Default::default() };
    let got = incoming_uses_over(&reads, &ids(&["dst"])).unwrap();
    assert_eq!(got.iter().map(|u| (u.kind.as_str(), u.line)).collect::<Vec<_>>(), vec![("references", 12)]);
}

#[test]
fn contains_exports_and_unindexed_ends_are_not_uses() {
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs"), node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Contains), edge("src", "dst", EdgeKind::Exports), edge("gone", "dst", EdgeKind::Calls), edge("src", "gone", EdgeKind::Calls)], ..Default::default() };
    assert_eq!(incoming_uses_over(&reads, &ids(&["dst", "gone"])).unwrap(), vec![]);
}

#[test]
fn no_targets_read_nothing() {
    let reads = Reads::default();
    assert_eq!(incoming_uses_over(&reads, &[]).unwrap(), vec![]);
    assert_eq!(reads.calls.get(), 0);
}
