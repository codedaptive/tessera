//! Fixtures for the engine unit tests: hand-made nodes and edges, and a small project cold-built into a store.

use std::path::{Path, PathBuf};

use crate::resolve::context::MemoryContext;
use crate::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use crate::store::{Store, StoreBatch};
use crate::sync::git::fake_git::temp_dir;
use crate::sync::{index_repo, new_index_result, IndexOptions, NoSearchSink, SyncResult};

/// A Rust function node `name` in `file` at `line`, its id `id`.
pub(super) fn node(id: &str, file: &str, name: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

/// A `calls` edge from `source` to `target` at line 1, stamped with `ref_name` when given, as resolution stamps
/// the edges it makes.
pub(super) fn call(source: &str, target: &str, ref_name: Option<&str>) -> Edge {
    let metadata = ref_name.map(|name| {
        let mut map = serde_json::Map::new();
        map.insert("refName".into(), name.into());
        map.insert("refKind".into(), "calls".into());
        map
    });
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata,
        line: Some(1),
        column: Some(0),
        provenance: None,
    }
}

/// A fresh store in a temp folder holding exactly `nodes` and `edges` (no file records).
pub(super) fn hand_store(name: &str, nodes: &[Node], edges: &[Edge]) -> (PathBuf, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    store.write_batch(&StoreBatch { nodes, edges, ..StoreBatch::default() }).unwrap();
    (dir, store)
}

/// Writes `body` to `root`/`rel`, creating its folders; an empty `body` deletes the file.
pub(super) fn put(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    if body.is_empty() {
        std::fs::remove_file(path).unwrap();
        return;
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// A temp project (outside git, so discovery walks it) with `files`, cold-built into a store beside it with
/// `indexed_at` 1. Returns the project root and the store.
pub(super) fn built(name: &str, files: &[(&str, &str)]) -> (PathBuf, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    for (rel, body) in files {
        put(&root, rel, body);
    }
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), threads: 2, ..IndexOptions::default() };
    index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (root, store)
}

/// A sync result before any work, its re-extraction expecting `files`.
pub(super) fn empty_sync_result(files: usize) -> SyncResult {
    SyncResult {
        success: false,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(files, 0.0),
        warnings: Vec::new(),
    }
}

/// Every file record, node and edge `store` holds, as sorted lines, for comparing two stores.
pub(super) fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("{e:?}")));
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
    }
    rows.sort();
    rows
}

/// A resolution context holding what a cold build of `root` as it is now would store: the store's stand-in until
/// the resolve lane's store-backed context lands. Node ids depend only on the file, kind, name and position, so
/// they are the ids a sync of the same tree writes.
pub(super) fn context_of(root: &Path) -> MemoryContext {
    let dir = temp_dir("engine-context");
    let store = Store::open_writer(&dir.join("context.db")).unwrap();
    index_repo(root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    let mut ctx = MemoryContext::default();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            ctx.add_node(node);
        }
        ctx.add_file(&file.path, &std::fs::read_to_string(root.join(&file.path)).unwrap());
    }
    ctx
}
