use std::collections::HashSet;

use super::engine_test_support::{call, hand_store, node};
use super::incoming_edges::incoming_edges;
use crate::shared::Language;

#[test]
fn only_edges_from_other_files_come_back_with_their_source_file() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "b", 1), node("b2", "b.rs", "c", 3)];
    let edges = [call("a1", "b1", Some("b")), call("b2", "b1", Some("b")), call("ghost", "b2", Some("c"))];
    let (_dir, store) = hand_store("incoming-edges", &nodes, &edges);
    let (prior, incoming) = incoming_edges(&store, "b.rs", &HashSet::new()).unwrap();
    assert_eq!(prior.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
    assert_eq!(incoming.len(), 1, "the in-file edge and the one from no stored node are left out: {incoming:?}");
    assert_eq!(incoming[0].edge, edges[0]);
    assert_eq!((incoming[0].source_file.as_str(), incoming[0].source_language), ("a.rs", Language::Rust));
}

#[test]
fn edges_from_a_rewritten_file_are_left_out() {
    let nodes = [node("a1", "a.rs", "a", 1), node("c1", "c.rs", "c", 1), node("b1", "b.rs", "b", 1)];
    let edges = [call("a1", "b1", Some("b")), call("c1", "b1", Some("b"))];
    let (_dir, store) = hand_store("incoming-edges-rewritten", &nodes, &edges);
    let rewritten: HashSet<String> = ["c.rs".to_string()].into();
    let (prior, incoming) = incoming_edges(&store, "b.rs", &rewritten).unwrap();
    assert_eq!(prior.len(), 1);
    let sources: Vec<&str> = incoming.iter().map(|i| i.source_file.as_str()).collect();
    assert_eq!(sources, ["a.rs"]);
}

#[test]
fn a_file_with_nothing_stored_has_nothing_incoming() {
    let (_dir, store) = hand_store("incoming-edges-none", &[node("a1", "a.rs", "a", 1)], &[]);
    let (prior, incoming) = incoming_edges(&store, "new.rs", &HashSet::new()).unwrap();
    assert!(prior.is_empty() && incoming.is_empty());
}
