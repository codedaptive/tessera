use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use serde_json::json;
use shared::{Edge, EdgeKind, Node, NodeKind};
use store::{EdgeReads, NameSubstringMatch, NameSubstringOptions, NodeReads, StoreError};
use super::{store_over, BlastNode, BlastStore, IncomingEdge};

#[derive(Default)]
struct Reads { nodes: Vec<Node>, edges: Vec<Edge>, edge_calls: Cell<usize> }
impl NodeReads for Reads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> { Ok(self.nodes.iter().find(|n| n.id == id).cloned()) }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| ids.contains(&n.id.as_str())).cloned().collect()) }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| n.file_path == path).cloned().collect()) }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_substring(&self, _: &str, _: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError> { unimplemented!() }
}
impl EdgeReads for Reads {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.edge_calls.set(self.edge_calls.get() + 1);
        Ok(self.edges.iter().filter(|e| ids.contains(&e.target.as_str()) && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect())
    }
}
fn node(id: &str, kind: &str, path: &str, start: u32, end: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": id, "qualifiedName": id,
        "filePath": path, "language": "rust", "startLine": start, "endLine": end,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0})).unwrap()
}
fn edge(source: &str, target: &str, kind: EdgeKind, resolved_by: Option<&str>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind,
        metadata: resolved_by.map(|r| json!({"resolvedBy":r}).as_object().unwrap().clone()),
        line: None, column: None, provenance: None }
}
fn ids(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).into()).collect() }

#[test]
fn file_node_requires_file_kind_and_converts_span() {
    let reads = Reads { nodes: vec![node("file:a", "file", "a", 1, 24), node("file:b", "function", "b", 3, 8)], ..Default::default() };
    let store = store_over(&reads);
    assert_eq!(store.file_node("a").unwrap(), Some(BlastNode { id: "file:a".into(), name: "file:a".into(), kind: "file".into(), path: "a".into(), span: "L1-L24".into() }));
    assert_eq!(store.file_node("b").unwrap(), None);
    assert_eq!(store.file_node("missing").unwrap(), None);
}

#[test]
fn overlapping_symbols_filter_nonseeds_and_sort_start_end_id() {
    let reads = Reads { nodes: vec![
        node("z", "function", "a", 5, 10), node("short", "method", "a", 5, 6),
        node("a", "class", "a", 5, 10), node("early", "function", "a", 2, 5),
        node("outside", "function", "a", 11, 12), node("other", "function", "b", 5, 8),
        node("f", "file", "a", 1, 20), node("i", "import", "a", 5, 7),
        node("e", "export", "a", 5, 7), node("p", "parameter", "a", 5, 7), node("r", "route", "a", 5, 7),
    ], ..Default::default() };
    let result = store_over(&reads).symbols_overlapping("a", 5, 10).unwrap();
    assert_eq!(result.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["early", "a", "z", "short"]);
    assert_eq!(result[0].span, "L2-L5");
}

#[test]
fn incoming_edges_sort_and_classify_questionable_calls() {
    let reads = Reads { nodes: vec![node("t", "function", "a", 1, 2), node("u", "function", "b", 1, 2),
        node("same", "function", "a", 1, 2), node("different", "function", "b", 1, 2), node("fuzzy", "function", "a", 1, 2)],
        edges: vec![edge("same", "t", EdgeKind::Calls, Some("exact-match")), edge("fuzzy", "t", EdgeKind::Calls, Some("fuzzy")),
            edge("different", "t", EdgeKind::Calls, Some("exact-match")), edge("same", "t", EdgeKind::Contains, Some("fuzzy")),
            edge("same", "u", EdgeKind::Calls, None)], ..Default::default() };
    let result = store_over(&reads).incoming_edges(&ids(&["t", "u"]), &["contains", "calls"]).unwrap();
    assert_eq!(result, vec![
        IncomingEdge { source: "different".into(), target: "t".into(), kind: "calls".into(), questionable: true },
        IncomingEdge { source: "fuzzy".into(), target: "t".into(), kind: "calls".into(), questionable: true },
        IncomingEdge { source: "same".into(), target: "t".into(), kind: "calls".into(), questionable: false },
        IncomingEdge { source: "same".into(), target: "t".into(), kind: "contains".into(), questionable: false },
        IncomingEdge { source: "same".into(), target: "u".into(), kind: "calls".into(), questionable: false },
    ]);
}

#[test]
fn empty_or_unknown_incoming_filter_never_reads_all_kinds() {
    let reads = Reads::default();
    let store = store_over(&reads);
    assert!(store.incoming_edges(&[], &["calls"]).unwrap().is_empty());
    assert!(store.incoming_edges(&ids(&["t"]), &[]).unwrap().is_empty());
    assert!(store.incoming_edges(&ids(&["t"]), &["unknown"]).unwrap().is_empty());
    assert_eq!(reads.edge_calls.get(), 0);
}

#[test]
fn nodes_by_ids_drops_missing_nodes_and_converts_fields() {
    let reads = Reads { nodes: vec![node("one", "method", "a.rs", 7, 19)], ..Default::default() };
    assert_eq!(store_over(&reads).nodes_by_ids(&ids(&["missing", "one"])).unwrap(), vec![BlastNode {
        id: "one".into(), name: "one".into(), kind: "method".into(), path: "a.rs".into(), span: "L7-L19".into(),
    }]);
}

#[test]
fn source_paths_include_all_kinds_and_drop_missing_sources() {
    let reads = Reads { nodes: vec![node("a", "function", "a.rs", 1, 1), node("b", "function", "b.rs", 1, 1)],
        edges: vec![edge("a", "t", EdgeKind::Calls, None), edge("a", "t", EdgeKind::Contains, None),
            edge("b", "t", EdgeKind::Imports, None), edge("missing", "t", EdgeKind::Returns, None)], ..Default::default() };
    assert_eq!(store_over(&reads).incoming_source_paths(&ids(&["t", "none"])).unwrap(),
        HashMap::from([("t".into(), BTreeSet::from(["a.rs".into(), "b.rs".into()]))]));
}

#[test]
fn in_degree_counts_rows_of_every_kind_including_missing_sources() {
    let reads = Reads { edges: vec![edge("a", "t", EdgeKind::Calls, None), edge("a", "t", EdgeKind::Contains, None),
        edge("missing", "t", EdgeKind::Returns, None), edge("a", "u", EdgeKind::Imports, None)], ..Default::default() };
    assert_eq!(store_over(&reads).in_degree(&ids(&["t", "u", "none"])).unwrap(), HashMap::from([("t".into(), 3), ("u".into(), 1)]));
}
