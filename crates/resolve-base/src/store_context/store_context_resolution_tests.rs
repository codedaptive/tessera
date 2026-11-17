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

mod integration {
    use super::*;

    #[test]
    fn zit_file_reads_come_from_the_root_on_disk() {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.read_file("tsconfig.json").as_deref(), Some("{}\n"));
        assert_eq!(ctx.read_file("missing.json"), None);
        assert!(ctx.file_exists("src/a.ts"));
        assert!(ctx.file_exists("node_modules/lib/package.json"));
        assert!(ctx.file_exists("src"), "a directory counts as an existing entry");
        assert!(ctx.is_directory(""));
        assert!(ctx.is_directory("node_modules/lib"));
        assert!(!ctx.is_directory("src/a.ts"));
        assert_eq!(ctx.list_directories(""), ["node_modules", "src"]);
        assert_eq!(ctx.list_directories("node_modules"), ["lib"]);
        assert!(ctx.list_directories("src").is_empty());
        assert!(ctx.list_directories("nowhere").is_empty());
    }

    #[test]
    fn zit_lexical_root_rejects_existing_parent_file() {
        let t = TempStore::new("lexical-parent");
        std::fs::write(t.root().parent().unwrap().join("outside.ts"), "outside").unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(!ctx.file_exists("../outside.ts"));
    }

    #[test]
    fn zit_lexical_root_collapses_missing_intermediate_directory() {
        let t = TempStore::new("lexical-collapse");
        t.write("src/a.ts", "a");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("missing/../src/a.ts"));
    }

    #[cfg(unix)]
    #[test]
    fn zit_lexical_root_follows_in_root_symlink_outside() {
        let t = TempStore::new("lexical-symlink");
        let outside = t.root().parent().unwrap().join("outside.ts");
        std::fs::write(&outside, "outside").unwrap();
        std::os::unix::fs::symlink(outside, t.root().join("link.ts")).unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("link.ts"));
    }

    #[test]
    fn zit_lexical_root_rejects_absolute_sibling_prefix() {
        let t = TempStore::new("lexical-sibling");
        let sibling = t.root().parent().unwrap().join("root2");
        std::fs::create_dir(&sibling).unwrap();
        std::fs::write(sibling.join("x.ts"), "outside").unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(!ctx.file_exists(sibling.join("x.ts").to_str().unwrap()));
    }

    #[test]
    fn zit_file_exists_directory_within_root_but_not_outside() {
        let t = TempStore::new("lexical-directory");
        std::fs::create_dir(t.root().join("src")).unwrap();
        std::fs::create_dir(t.root().parent().unwrap().join("outside")).unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src"));
        assert!(!ctx.file_exists("../outside"));
    }

    fn indexed_only(path: &str) -> TempStore {
        let t = TempStore::new("indexed-only");
        t.store.write_batch(&StoreBatch {
            files: &[record(path)],
            ..StoreBatch::default()
        }).unwrap();
        t
    }

    #[test]
    fn zit_file_exists_indexed_missing_from_disk() {
        let t = indexed_only("src/a.ts");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src/a.ts"));
    }

    #[test]
    fn zit_file_exists_indexed_missing_with_memos_disabled() {
        let t = indexed_only("src/a.ts");
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), super::super::MemoBounds::none());
        assert!(!ctx.file_exists("src/a.ts"));
    }

    #[test]
    fn zit_file_exists_indexed_backslash_query() {
        let t = indexed_only("src/a.ts");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src\\a.ts"));
    }

    #[test]
    fn zit_file_exists_indexed_path_precedes_lexical_guard() {
        let t = indexed_only("../outside.ts");
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("../outside.ts"));
    }

    #[test]
    fn zit_file_exists_known_path_neither_probes_disk_nor_counts_a_memo_hit() {
        let t = indexed_only("src/a.ts");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.get_all_files(), ["src/a.ts"]);
        assert!(ctx.file_exists("src/a.ts"));
        let cold = ctx.profile();
        assert_eq!(cold.reads.get("disk:is_file").map_or(0, |c| c.calls), 0);
        assert_eq!(cold.methods["file_exists"].memo_hits, 0, "the indexed-list lookup is not a memo hit");
        assert!(ctx.file_exists("src/a.ts"));
        let warm = ctx.profile();
        assert_eq!(warm.reads.get("disk:is_file").map_or(0, |c| c.calls), 0);
        assert_eq!(warm.methods["file_exists"].memo_hits, 1, "the second call is the memo's");
    }

    #[test]
    fn zit_lexical_root_read_file_remains_unguarded() {
        let t = TempStore::new("lexical-read");
        std::fs::write(t.root().parent().unwrap().join("outside.ts"), "outside content").unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.read_file("../outside.ts").as_deref(), Some("outside content"));
    }
}

#[test]
fn project_root_is_the_root_the_context_was_given() {
    let t = TempStore::new("store-context-root");
    let ctx = StoreContext::new(&t.store, "/work/app");
    assert_eq!(ctx.project_root(), Some(std::path::PathBuf::from("/work/app")));
}
