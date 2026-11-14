use super::{fake_reads_tests::{ids, node, Reads}, orphans_store_over};
use crate::orphans::{NodeDetail, OrphanNode, OrphansStore};

#[test]
fn symbols_overlapping_selects_path_and_inclusive_span() {
    let mut a = node("a", "Alpha", "function", "a.rs");
    a.start_line = 3; a.end_line = 7;
    let reads = Reads { nodes: vec![a, node("b", "Beta", "function", "b.rs"), node("c", "Later", "function", "a.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).symbols_overlapping("a.rs", 7, 8).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!((&*got[0].id, &*got[0].name, &*got[0].kind, &*got[0].path, &*got[0].span), ("a", "Alpha", "function", "a.rs", "L3-L7"));
}

#[test]
fn nodes_by_ids_maps_selected_nodes_to_blast_nodes() {
    let reads = Reads { nodes: vec![node("a", "Alpha", "class", "a.rs"), node("b", "Beta", "function", "b.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).nodes_by_ids(&ids(&["b", "missing"])).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!((&*got[0].id, &*got[0].name, &*got[0].kind, &*got[0].path, &*got[0].span), ("b", "Beta", "function", "b.rs", "L10-L20"));
}

#[test]
fn details_map_selected_nodes_columns_and_language() {
    let reads = Reads { nodes: vec![node("a", "Alpha", "class", "a.rs"), node("b", "Beta", "function", "b.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).details(&ids(&["a", "missing"])).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got.get("a"), Some(&NodeDetail { language: "rust".into(), start_column: 2, end_column: 9 }));
}

#[test]
fn types_named_intersects_names_and_kinds_listing_each_node_once() {
    let reads = Reads { nodes: vec![node("a", "Widget", "class", "a.rs"), node("b", "Widget", "function", "b.rs"), node("c", "Other", "class", "c.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).types_named(&ids(&["Widget", "Widget"]), &["class"]).unwrap();
    assert_eq!(got, vec![OrphanNode { id: "a".into(), name: "Widget".into(), kind: "class".into(), path: "a.rs".into(), start_line: 10, end_line: 20, start_column: 2, end_column: 9, language: "rust".into() }]);
}

#[test]
fn types_named_with_no_kinds_is_empty() {
    let reads = Reads { nodes: vec![node("a", "Widget", "class", "a.rs")], ..Default::default() };
    assert!(orphans_store_over(&reads).types_named(&ids(&["Widget"]), &[]).unwrap().is_empty());
}
