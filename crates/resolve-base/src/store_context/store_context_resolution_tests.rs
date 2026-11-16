//! `ResolutionContext` for `StoreContext`: file reads from the root on disk, and the root it was given. Graph reads
//! through the store and the memos are repo integration tests in crates/tessera/tests/resolve/store_context_resolution.rs.

use super::StoreContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use crate::test_support::TempStore;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::StoreBatch;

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

#[test]
fn project_root_is_the_root_the_context_was_given() {
    let t = TempStore::new("store-context-root");
    let ctx = StoreContext::new(&t.store, "/work/app");
    assert_eq!(ctx.project_root(), Some(std::path::PathBuf::from("/work/app")));
}
