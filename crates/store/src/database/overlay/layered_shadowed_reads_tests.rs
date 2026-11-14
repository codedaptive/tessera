use std::sync::Arc;

use shared::{EdgeKind, ReferenceKind};

use super::overlay_fixture_tests::fixture;
use crate::database::test_store::file;
use crate::{EdgeKey, ReferenceKey, Store, StoreBatch, StoreError};

#[test]
fn gathers_shadowed_paths_their_base_nodes_and_the_override_keys() {
    let f = fixture("shadowed-reads-build");
    let shadow = f.layer.shadowed_reads().unwrap();
    assert_eq!(shadow.paths().iter().map(String::as_str).collect::<Vec<_>>(), ["a.ts", "d.ts"]);
    let mut ids: Vec<_> = shadow.nodes().iter().map(|n| n.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["old-a", "old-d"]);
    let edge = EdgeKey { source: "b1".into(), target: "b2".into(), kind: EdgeKind::Calls, line: Some(3), col: None };
    assert_eq!(shadow.edge_overrides().iter().collect::<Vec<_>>(), [&edge]);
    let reference = ReferenceKey {
        from_node_id: "b1".into(),
        reference_name: "replace".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        col: 2,
    };
    assert_eq!(shadow.reference_overrides().iter().collect::<Vec<_>>(), [&reference]);
}

#[test]
fn a_stale_overlay_gathers_nothing() {
    let f = fixture("shadowed-reads-stale");
    let writer = Store::open_writer(f.layer.base.layer_id().path()).unwrap();
    writer.write_batch(&StoreBatch { files: &[file("moved.ts", "m")], ..Default::default() }).unwrap();
    assert!(matches!(f.layer.shadowed_reads(), Err(StoreError::StaleLayer { .. })));
}

#[test]
fn an_overlay_write_replaces_the_cached_set() {
    let f = fixture("shadowed-reads-cache");
    let first = f.layer.shadowed_reads().unwrap();
    assert!(Arc::ptr_eq(&first, &f.layer.shadowed_reads().unwrap()));
    f.layer.overlay.write_batch(&StoreBatch { files: &[file("b.ts", "rewritten")], ..Default::default() }).unwrap();
    let after = f.layer.shadowed_reads().unwrap();
    assert!(after.hides_path("b.ts"));
    assert!(after.hides_node("b1"));
    assert!(!first.hides_path("b.ts"));
}
