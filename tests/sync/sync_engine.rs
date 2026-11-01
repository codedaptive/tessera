//! The sync engine end to end: a small multi-language repository cold-built into a store, then edited, added to
//! and deleted from on disk, and synced, whole-tree and by named paths. The synced store is compared row by row
//! with a cold build of the final tree, and the search sidecar's calls are checked against a reader that sees only
//! committed rows.

use std::path::Path;

use tessera::shared::Node;
use tessera::store::Store;
use tessera::sync::{
    index_repo, sync_paths, sync_repo, ChangeSet, IndexOptions, NoSearchSink, RecordingSearchSink, SearchSink,
    SinkCall, SystemGit, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY,
};

use crate::support::{git, temp_tree, write};

/// Rust (a call across two files), TypeScript, Swift, Python and yaml.
fn repository(root: &Path) {
    write(root, "src/greet.rs", "pub fn greet() {\n    helper();\n}\n");
    write(root, "src/helper.rs", "pub fn helper() {}\n");
    write(root, "web/app.ts", "export function render(): void {}\n");
    write(root, "Sources/App/Model.swift", "class Model {\n    func load() {}\n}\n");
    write(root, "config/settings.yaml", "server:\n  port: 8080\n");
}

/// Edit the TypeScript file, add a Python one, delete the Swift one.
fn change(root: &Path) {
    write(root, "web/app.ts", "export function render(): void {}\nexport class Widget {}\n");
    write(root, "tools/run.py", "def run():\n    return 1\n");
    std::fs::remove_file(root.join("Sources/App/Model.swift")).unwrap();
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

/// Every file record, node and edge, as sorted lines.
fn snapshot(store: &Store) -> Vec<String> {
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

/// Records the calls, and at `begin` what a separate reader of the index sees: only committed rows.
struct CommittedView {
    calls: RecordingSearchSink,
    reader: Store,
    seen_at_begin: Option<Vec<(String, String)>>,
}

impl SearchSink for CommittedView {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.calls.rebuild(nodes)
    }
    fn begin(&mut self) -> Result<(), String> {
        self.seen_at_begin = Some(self.reader.file_hashes().unwrap());
        self.calls.begin()
    }
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        self.calls.replace_file(path, nodes)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        self.calls.remove_file(path)
    }
    fn commit(&mut self) -> Result<(), String> {
        self.calls.commit()
    }
    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        self.calls.discard(db_path)
    }
    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        self.calls.stamp(revision)
    }
}

#[test]
fn an_edit_an_add_and_a_delete_sync_to_what_a_cold_build_of_the_final_tree_stores() {
    let tree = temp_tree("sync-engine");
    let root = tree.root.join("repo");
    repository(&root);
    let db = tree.root.join("index.db");
    let store = build(&root, &db);
    change(&root);
    let reader = Store::open_reader(&db).unwrap();
    let mut sink = CommittedView { calls: RecordingSearchSink::default(), reader, seen_at_begin: None };
    let result = sync_repo(&root, &store, &options(), &mut sink, &mut |_| {}, None).unwrap();

    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.added, ["tools/run.py"]);
    assert_eq!(result.modified, ["web/app.ts"]);
    assert_eq!(result.removed, ["Sources/App/Model.swift"]);
    assert_eq!(result.unchanged, 3);
    let cold = build(&root, &tree.root.join("cold.db"));
    assert_eq!(snapshot(&store), snapshot(&cold));

    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(
        sink.calls.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "tools/run.py".into(), node_ids: ids("tools/run.py") },
            SinkCall::ReplaceFile { path: "web/app.ts".into(), node_ids: ids("web/app.ts") },
            SinkCall::RemoveFile { path: "Sources/App/Model.swift".into() },
            SinkCall::Stamp { revision: store.revision().unwrap() },
            SinkCall::Commit,
        ]
    );
    assert_eq!(sink.seen_at_begin, Some(cold.file_hashes().unwrap()), "the batch starts after the store's commits");
}

#[test]
fn named_paths_sync_only_what_changed_and_an_unchanged_one_costs_no_work() {
    let tree = temp_tree("sync-engine-paths");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));
    let helper_before = store.nodes_by_file("src/helper.rs").unwrap();
    change(&root);
    let changes = ChangeSet {
        added: vec!["tools/run.py".into()],
        changed: vec!["web/app.ts".into(), "src/helper.rs".into()],
        removed: vec!["Sources/App/Model.swift".into()],
        full_rescan: false,
    };
    let later = IndexOptions { indexed_at: Some(2_000), ..options() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &later, None, &mut sink, &mut |_| {}, None).unwrap();

    assert!(result.success, "{result:?}");
    assert_eq!((result.files_checked, result.unchanged), (4, 1));
    assert_eq!((result.added.len(), result.modified.len(), result.removed.len()), (1, 1, 1));
    assert_eq!(result.extraction.files_discovered, 2, "only the added and the edited file are extracted");
    assert_eq!(store.file_by_path("src/helper.rs").unwrap().unwrap().indexed_at, 1_000);
    assert_eq!(store.nodes_by_file("src/helper.rs").unwrap(), helper_before);
    assert!(!sink.calls.iter().any(|c| matches!(c, SinkCall::ReplaceFile { path, .. } if path == "src/helper.rs")));
    assert_eq!(store.file_by_path("web/app.ts").unwrap().unwrap().indexed_at, 2_000);
}

#[test]
fn in_a_git_repository_a_whole_tree_sync_stamps_head_and_keeps_the_uncommitted_paths() {
    let tree = temp_tree("sync-engine-git");
    let root = tree.root.join("repo");
    repository(&root);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let store = build(&root, &tree.root.join("index.db"));
    change(&root);
    let options = IndexOptions { git: Some(&SystemGit), ..options() };
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    let expected = format!(r#"{{"commit":"{head}","paths":["Sources/App/Model.swift","tools/run.py","web/app.ts"]}}"#);
    assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), Some(expected));
}
