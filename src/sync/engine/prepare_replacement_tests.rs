use super::engine_test_support::{call, hand_store, node};
use super::prepare_replacement::prepare_replacement;
use super::replacement_report::ReplacementReport;
use crate::shared::Node;
use crate::sync::{FileBundle, FileOutcome};

fn bundle(path: &str, nodes: Vec<Node>) -> FileBundle {
    FileBundle {
        path: path.into(),
        outcome: FileOutcome::Indexed,
        nodes,
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors: Vec::new(),
    }
}

#[test]
fn old_rows_go_and_other_files_edges_follow_their_target_or_become_references() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b-keep", "b.rs", "keep", 1), node("b-gone", "b.rs", "gone", 3)];
    let edges = [call("a1", "b-keep", Some("keep")), call("a1", "b-gone", Some("gone"))];
    let (_dir, store) = hand_store("prepare-replacement", &nodes, &edges);
    let mut new = bundle("b.rs", vec![node("b-keep-moved", "b.rs", "keep", 7)]);
    let report = prepare_replacement(&store, &mut new).unwrap();
    assert_eq!(
        report,
        ReplacementReport { nodes_removed: 2, edges_reattached: 1, references_resurrected: 1 }
    );
    assert!(store.nodes_by_file("b.rs").unwrap().is_empty());
    assert!(store.edges_out("a1", &[]).unwrap().is_empty(), "the old edges went with their targets");
    assert_eq!(new.edges, [call("a1", "b-keep-moved", Some("keep"))]);
    assert_eq!(new.references[0].reference_name, "gone");
}

#[test]
fn a_new_file_deletes_and_adds_nothing() {
    let (_dir, store) = hand_store("prepare-replacement-new", &[node("a1", "a.rs", "a", 1)], &[]);
    let mut new = bundle("new.rs", vec![node("n1", "new.rs", "n", 1)]);
    assert_eq!(prepare_replacement(&store, &mut new).unwrap(), ReplacementReport::default());
    assert!(new.edges.is_empty() && new.references.is_empty());
    assert_eq!(store.counts().unwrap().nodes, 1);
}
