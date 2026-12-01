//! Test-only: an overlay write handle and a plain store written with the same rows and changes, for the three
//! resolution-edge reads.

use shared::{Edge, EdgeKind, Language, Node, Provenance};

use crate::database::test_store::{edge, file, node, writer};
use crate::database::ResolutionEdge;
use crate::test_dir::TestDir;
use crate::{LayeredStore, Store, StoreBatch};

/// One resolution edge as the equality checks compare it: source, target, kind, source file and source language.
pub(super) type Keyed = (String, String, &'static str, String, Language);

/// A call edge `source -> target` at `line` whose metadata names `name` as its `refName`.
pub(super) fn ref_edge(source: &str, target: &str, name: &str, line: u32) -> Edge {
    let mut row = edge(source, target, EdgeKind::Calls, Some(line));
    row.metadata = Some(serde_json::json!({ "refName": name }).as_object().cloned().unwrap_or_default());
    row
}

/// A Python function node `id` named `name` in `file` at line 1.
fn python(id: &str, name: &str, file_path: &str) -> Node {
    Node { language: Language::Python, ..node(id, name, file_path, 1) }
}

/// The base rows, edge ids 1-7 in this order: calls `a -> b` line 1 (`beta`), `g -> b` line 2 (`beta`), `b -> a`
/// line 3 (`alpha`), contains `a -> b` line 4, calls `y -> a` line 5 (`alpha`, a Python source), a heuristic call
/// `a -> b` line 9 (`beta`), calls `b -> g` line 7 (`gamma`). Nodes `a` (alpha, a.ts), `b` (beta, b.ts), `g`
/// (gamma, g.ts), `y` (why, y.py).
fn base_rows(store: &Store) {
    let mut heuristic = ref_edge("a", "b", "beta", 9);
    heuristic.provenance = Some(Provenance::Heuristic);
    let edges = [
        ref_edge("a", "b", "beta", 1),
        ref_edge("g", "b", "beta", 2),
        ref_edge("b", "a", "alpha", 3),
        edge("a", "b", EdgeKind::Contains, Some(4)),
        ref_edge("y", "a", "alpha", 5),
        heuristic,
        ref_edge("b", "g", "gamma", 7),
    ];
    let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1), node("g", "gamma", "g.ts", 1), python("y", "why", "y.py")];
    let files = [file("a.ts", "a"), file("b.ts", "b"), file("g.ts", "g"), file("y.py", "y")];
    store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() }).unwrap();
}

/// The changes: g.ts deleted (its node and every edge from or to it), then node `n` (nu, n.ts) with calls `n -> b`
/// line 4 (`beta`) and `b -> n` line 6 (`nu`), an edge out of a base node; on the handle they are the overlay's
/// edges 1 and 2.
fn changes(store: &Store) {
    store.delete_file_rows("g.ts").unwrap();
    let edges = [ref_edge("n", "b", "beta", 4), ref_edge("b", "n", "nu", 6)];
    let batch = StoreBatch { nodes: &[node("n", "nu", "n.ts", 1)], edges: &edges, files: &[file("n.ts", "n")], ..Default::default() };
    store.write_batch(&batch).unwrap();
}

/// A write after the watermark: node `x` (ex, x.ts) with calls `x -> a` line 1 (`alpha`) and `x -> b` line 2
/// (`beta`); on the handle they are the overlay's edges 3 and 4.
pub(super) fn later(store: &Store) {
    let edges = [ref_edge("x", "a", "alpha", 1), ref_edge("x", "b", "beta", 2)];
    let batch = StoreBatch { nodes: &[node("x", "ex", "x.ts", 1)], edges: &edges, files: &[file("x.ts", "x")], ..Default::default() };
    store.write_batch(&batch).unwrap();
}

/// The overlay write handle over a base of `base_rows`, and a plain store of `base_rows`, each after `changes`.
pub(super) fn handle_and_plain(label: &str) -> (TestDir, Store, Store) {
    let (dir, base) = writer(label);
    base_rows(&base);
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
    base_rows(&plain);
    changes(&handle);
    changes(&plain);
    (dir, handle, plain)
}

/// `edge` as the equality checks compare it.
pub(super) fn keyed(edge: &ResolutionEdge) -> Keyed {
    let row = &edge.edge;
    (row.source.clone(), row.target.clone(), row.kind.as_str(), edge.source_file_path.clone(), edge.source_language)
}

/// The edges as `keyed`, sorted, for reads whose order is unspecified.
pub(super) fn keyed_set(edges: &[ResolutionEdge]) -> Vec<Keyed> {
    let mut rows: Vec<Keyed> = edges.iter().map(keyed).collect();
    rows.sort();
    rows
}

/// `(edge id, source, target)` of each edge, sorted by id.
pub(super) fn ids(edges: &[ResolutionEdge]) -> Vec<(i64, String, String)> {
    let mut rows: Vec<_> = edges.iter().map(|e| (e.edge_id, e.edge.source.clone(), e.edge.target.clone())).collect();
    rows.sort();
    rows
}

/// A `Keyed` row from literals.
pub(super) fn row(source: &str, target: &str, kind: &'static str, file_path: &str, language: Language) -> Keyed {
    (source.into(), target.into(), kind, file_path.into(), language)
}
