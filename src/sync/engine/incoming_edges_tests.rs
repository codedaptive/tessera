use super::engine_test_support::{call, hand_store, node};
use super::incoming_edges::incoming_edges;
use crate::shared::Language;

#[test]
fn only_edges_from_other_files_come_back_with_their_source_file() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "b", 1), node("b2", "b.rs", "c", 3)];
    let edges = [call("a1", "b1", Some("b")), call("b2", "b1", Some("b")), call("ghost", "b2", Some("c"))];
    let (_dir, store) = hand_store("incoming-edges", &nodes, &edges);
    let (prior, incoming) = incoming_edges(&store, "b.rs").unwrap();
    assert_eq!(prior.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
    assert_eq!(incoming.len(), 1, "the in-file edge and the one from no stored node are left out: {incoming:?}");
    assert_eq!(incoming[0].edge, edges[0]);
    assert_eq!((incoming[0].source_file.as_str(), incoming[0].source_language), ("a.rs", Language::Rust));
}

#[test]
fn a_file_with_nothing_stored_has_nothing_incoming() {
    let (_dir, store) = hand_store("incoming-edges-none", &[node("a1", "a.rs", "a", 1)], &[]);
    let (prior, incoming) = incoming_edges(&store, "new.rs").unwrap();
    assert!(prior.is_empty() && incoming.is_empty());
}
