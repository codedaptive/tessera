use ::shared::{Edge, EdgeKind};
use crate::database::test_store::seeded;
use crate::{EdgeReads, Store};

fn endpoints(edges: Vec<Edge>) -> Vec<(String, String)> {
    let mut result: Vec<_> = edges.into_iter().map(|edge| (edge.source, edge.target)).collect();
    result.sort();
    result
}

#[test]
fn edges_out_selects_source_and_kind() {
    let (_dir, store) = seeded("layer-edges-out");
    assert_eq!(endpoints(<Store as EdgeReads>::edges_out(&store, "a2", &[EdgeKind::References]).unwrap()), [("a2".into(), "a1".into())]);
    assert!(<Store as EdgeReads>::edges_out(&store, "missing", &[EdgeKind::Calls]).unwrap().is_empty());
}

#[test]
fn edges_in_selects_target_and_kind() {
    let (_dir, store) = seeded("layer-edges-in");
    assert_eq!(endpoints(<Store as EdgeReads>::edges_in(&store, "b1", &[EdgeKind::Calls]).unwrap()), [("a1".into(), "b1".into()), ("a2".into(), "b1".into())]);
    assert!(<Store as EdgeReads>::edges_in(&store, "missing", &[EdgeKind::Calls]).unwrap().is_empty());
}

#[test]
fn edges_out_of_selects_multiple_sources_and_kind() {
    let (_dir, store) = seeded("layer-edges-out-of");
    assert_eq!(endpoints(<Store as EdgeReads>::edges_out_of(&store, &["a1", "a2"], &[EdgeKind::Calls]).unwrap()), [("a1".into(), "b1".into()), ("a2".into(), "b1".into())]);
    assert!(<Store as EdgeReads>::edges_out_of(&store, &[], &[EdgeKind::Calls]).unwrap().is_empty());
}

#[test]
fn edges_into_selects_multiple_targets_and_kind() {
    let (_dir, store) = seeded("layer-edges-into");
    assert_eq!(endpoints(<Store as EdgeReads>::edges_into(&store, &["a1", "b1"], &[EdgeKind::References]).unwrap()), [("a2".into(), "a1".into())]);
    assert!(<Store as EdgeReads>::edges_into(&store, &[], &[EdgeKind::Calls]).unwrap().is_empty());
}
