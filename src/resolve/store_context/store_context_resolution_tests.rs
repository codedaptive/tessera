//! `ResolutionContext` for `StoreContext`: graph reads through the store, file reads from the root on disk.

use super::StoreContext;
use crate::resolve::context::ResolutionContext;
use crate::resolve::test_support::{node, TempStore};
use crate::shared::{Edge, EdgeKind, FileRecord, Language, Node, NodeKind, UnresolvedReference};
use crate::store::StoreBatch;

fn record(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language: Language::Typescript,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 1,
        errors: None,
        generated: None,
    }
}

fn edge(source: &str, target: &str, kind: EdgeKind, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: Some(line),
        column: Some(0),
        provenance: None,
    }
}

fn ts(id: &str, kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    node(
        id,
        kind,
        name,
        &format!("{file}::{name}"),
        file,
        Language::Typescript,
        line,
    )
}

/// Two indexed files, a class with an `extends` and an `implements` edge, and files on disk beside them.
fn project() -> TempStore {
    let t = TempStore::new("store-context");
    let nodes = [
        ts("child", NodeKind::Class, "Child", "src/b.ts", 5),
        ts("base", NodeKind::Class, "Base", "src/a.ts", 1),
        ts("iface", NodeKind::Interface, "Shape", "src/a.ts", 9),
        ts("helper", NodeKind::Function, "helper", "src/b.ts", 1),
    ];
    // Stored in kind order (`extends` before `implements`), whatever the write order.
    let edges = [
        edge("child", "iface", EdgeKind::Implements, 5),
        edge("child", "base", EdgeKind::Extends, 5),
        edge("child", "helper", EdgeKind::Calls, 6),
    ];
    let files = [record("src/b.ts"), record("src/a.ts")];
    t.store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            ..StoreBatch::default()
        })
        .expect("write");
    t.write("src/a.ts", "export class Base {}\n");
    t.write("src/b.ts", "class Child {}\n");
    t.write("tsconfig.json", "{}\n");
    t.write("node_modules/lib/package.json", "{}\n");
    t
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

#[test]
fn graph_reads_come_from_the_store() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ids(ctx.get_nodes_in_file("src/b.ts")), ["helper", "child"]);
    assert_eq!(ids(ctx.get_nodes_by_name("Base")), ["base"]);
    assert_eq!(
        ids(ctx.get_nodes_by_qualified_name("src/a.ts::Shape")),
        ["iface"]
    );
    assert!(ctx.get_nodes_by_name("Missing").is_empty());
    assert_eq!(
        ctx.get_node_by_id("child").map(|n| n.name),
        Some("Child".into())
    );
    assert_eq!(ctx.get_node_by_id("ghost"), None);
    assert_eq!(ctx.get_all_files(), ["src/a.ts", "src/b.ts"]);
    assert!(ctx.is_indexed_file("src/a.ts"));
    assert!(!ctx.is_indexed_file("tsconfig.json"));
    assert!(ctx.take_error().is_none());
}

#[test]
fn supertype_nodes_are_the_targets_of_extends_and_implements_edges() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ids(ctx.get_supertype_nodes("child")), ["base", "iface"]);
    assert!(ctx.get_supertype_nodes("base").is_empty());
}

fn stored_reference(from: &str, name: &str, kind: EdgeKind) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line: 1,
        column: 0,
        file_path: Some("src/b.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

#[test]
fn unresolved_supertype_names_are_the_nodes_stored_supertype_references() {
    let t = project();
    let references = [
        stored_reference("child", "Zeta", EdgeKind::Implements),
        stored_reference("child", "Alpha", EdgeKind::Extends),
        stored_reference("child", "Alpha", EdgeKind::Implements),
        stored_reference("child", "helper", EdgeKind::Calls),
        stored_reference("base", "Other", EdgeKind::Extends),
    ];
    t.store
        .write_batch(&StoreBatch {
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(
        ctx.get_unresolved_supertype_names("child"),
        ["Alpha", "Zeta"]
    );
    assert_eq!(ctx.get_unresolved_supertype_names("base"), ["Other"]);
    assert!(ctx.get_unresolved_supertype_names("helper").is_empty());
    assert!(ctx.take_error().is_none());
}

#[test]
fn file_reads_come_from_the_root_on_disk() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.read_file("tsconfig.json").as_deref(), Some("{}\n"));
    assert_eq!(ctx.read_file("missing.json"), None);
    assert!(ctx.file_exists("src/a.ts"));
    assert!(ctx.file_exists("node_modules/lib/package.json"));
    assert!(!ctx.file_exists("src"), "a directory is not a file");
    assert!(ctx.is_directory(""));
    assert!(ctx.is_directory("node_modules/lib"));
    assert!(!ctx.is_directory("src/a.ts"));
    assert_eq!(ctx.list_directories(""), ["node_modules", "src"]);
    assert_eq!(ctx.list_directories("node_modules"), ["lib"]);
    assert!(ctx.list_directories("src").is_empty());
    assert!(ctx.list_directories("nowhere").is_empty());
}
