use super::engine_test_support::{call, hand_store, node};
use super::remove_tracked::remove_tracked;
use super::replacement_report::ReplacementReport;

#[test]
fn a_removed_file_loses_its_rows_and_stamped_edges_into_it_go_back_to_pending() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "helper", 1)];
    let mut unstamped = call("a1", "b1", None);
    unstamped.line = Some(2);
    let edges = [call("a1", "b1", Some("helper")), unstamped];
    let (_dir, store) = hand_store("remove-tracked", &nodes, &edges);
    let report = remove_tracked(&store, "b.rs").unwrap();
    assert_eq!(report, ReplacementReport { nodes_removed: 1, edges_reattached: 0, references_resurrected: 1 });
    assert!(store.nodes_by_file("b.rs").unwrap().is_empty());
    assert_eq!(store.counts().unwrap().edges, 0);
    let pending = store.pending_references_after(0, 10, None).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!((pending[0].from_node_id.as_str(), pending[0].reference_name.as_str()), ("a1", "helper"));
}

#[test]
fn a_path_with_nothing_stored_removes_nothing() {
    let (_dir, store) = hand_store("remove-tracked-none", &[node("a1", "a.rs", "a", 1)], &[]);
    assert_eq!(remove_tracked(&store, "gone.rs").unwrap(), ReplacementReport::default());
    assert_eq!(store.counts().unwrap().nodes, 1);
}
