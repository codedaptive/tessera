use super::engine_test_support::{built, put, snapshot};
use ::shared::EdgeKind;
use ::store::Store;
use ::repo_state::git::fake_git::temp_dir;
use crate::index_repo;
use crate::sync_repo;
use crate::IndexOptions;
use crate::IndexPhase;
use crate::NoSearchSink;
use crate::RecordingSearchSink;
use crate::ResolutionOutcome;
use crate::SinkCall;
use crate::SyncResult;

// A grouped use emits the two full bindings and one generic `crate` reference.
const A: &str = "use crate::{helper, other};\n\npub fn a() {\n    helper();\n    other();\n}\n";
const LIB: &str = "mod a;\nmod b;\nmod c;\npub use crate::{b::helper, c::other};\n";
const MOVED_LIB: &str = "mod a;\nmod b;\nmod d;\npub use crate::{b::helper, d::other};\n";

/// `a.rs` calls the crate's re-exported `helper` and `other`. Updating the root's re-export when `c.rs` moves to
/// `d.rs` keeps the caller unchanged and its imports valid, so the sync still tests reattachment and resurrection.
const FILES: [(&str, &str); 4] = [
    ("a.rs", A), ("b.rs", "pub fn helper() {}\n"), ("c.rs", "pub fn other() {}\n"), ("lib.rs", LIB),
];

/// A cold build of `root` as it is now, resolved, every row stamped `indexed_at` 1.
fn cold(root: &std::path::Path) -> (::repo_state::git::test_dir::TestDir, Store) {
    let dir = temp_dir("sync-repo-cold");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (dir, store)
}

fn sync(root: &std::path::Path, store: &Store) -> SyncResult {
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    let result = sync_repo(root, store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    result
}

#[test]
fn an_edit_an_add_and_a_delete_leave_the_store_a_cold_build_would_and_one_sidecar_batch() {
    let (root, store) = built("sync-repo", &FILES);
    put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
    put(&root, "c.rs", "");
    put(&root, "d.rs", "pub fn other() {}\n");
    put(&root, "lib.rs", MOVED_LIB);
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!((result.added.clone(), result.modified.clone(), result.removed.clone()), (
        vec!["d.rs".to_string()],
        vec!["b.rs".to_string(), "lib.rs".to_string()],
        vec!["c.rs".to_string()]
    ));
    assert_eq!((result.files_checked, result.unchanged), (4, 1));
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)));
    let (_cold_dir, cold_store) = cold(&root);
    assert_eq!(snapshot(&store), snapshot(&cold_store));
    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "d.rs".into(), node_ids: ids("d.rs") },
            SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids("b.rs") },
            SinkCall::ReplaceFile { path: "lib.rs".into(), node_ids: ids("lib.rs") },
            SinkCall::RemoveFile { path: "c.rs".into() },
            SinkCall::Stamp { revision: store.revision().unwrap() },
            SinkCall::Commit,
        ]
    );
}

#[test]
fn edges_follow_a_moved_target_and_rebind_from_a_deleted_one_trying_only_what_the_sync_wrote() {
    let (root, store) = built("sync-repo-resolve", &FILES);
    assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2, "both calls resolved");
    assert_eq!(store.counts().unwrap().pending_references, 0);

    put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
    put(&root, "c.rs", "");
    put(&root, "d.rs", "pub fn other() {}\n");
    put(&root, "lib.rs", MOVED_LIB);
    let result = sync(&root, &store);
    // Each target has the caller's call edge and full-binding import edge.
    assert_eq!((result.edges_reattached, result.references_resurrected), (2, 2), "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("{:?}", result.extraction.resolution)
    };
    // The rewritten root contributes three re-export references; the caller's call/import of `other` contributes
    // two resurrected ones. The generic `crate` reference has no crate-root target and is parked.
    assert_eq!((run.stats.total, run.deleted, run.parked), (5, 4, 1), "{run:?}");
    assert_eq!(run.counts.pending_references, 0);
    let (_cold_dir, cold_store) = cold(&root);
    assert_eq!(snapshot(&store), snapshot(&cold_store));
}

#[test]
fn a_re_extracted_caller_has_its_references_pending_again_and_resolved_again() {
    let (root, store) = built("sync-repo-caller", &FILES);
    put(&root, "a.rs", &format!("// edited\n{A}"));
    let result = sync(&root, &store);
    assert_eq!(result.modified, ["a.rs"]);
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("{:?}", result.extraction.resolution)
    };
    // Two calls and two full-binding imports resolve; the generic `crate` import reference is parked.
    assert_eq!((run.stats.total, run.deleted, run.parked), (5, 4, 1), "all references of a.rs tried: {run:?}");
    assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2);
    let (_cold_dir, cold_store) = cold(&root);
    assert_eq!(snapshot(&store), snapshot(&cold_store));
}

#[test]
fn with_resolution_off_the_synced_references_stay_pending() {
    let (root, store) = built("sync-repo-off", &FILES);
    put(&root, "a.rs", &format!("// edited\n{A}"));
    let options = IndexOptions { indexed_at: Some(1), resolve: false, ..IndexOptions::default() };
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }));
    assert_eq!(store.counts().unwrap().pending_references, 5, "two calls and three use-related references");
}

#[test]
fn an_unchanged_tree_does_no_work() {
    let (root, store) = built("sync-repo-unchanged", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink::default();
    let options = IndexOptions { indexed_at: Some(9), ..IndexOptions::default() };
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!((result.unchanged, result.extraction.files_discovered), (1, 0));
    assert!(sink.calls.is_empty());
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 1);
}

#[test]
fn an_unchanged_tree_does_not_resolve_again() {
    let (root, store) = built("sync-repo-unchanged-resolve", &FILES);
    let before = snapshot(&store);
    let mut reports = Vec::new();
    let options = IndexOptions::default();
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |p| reports.push(p.phase), None).unwrap();
    let ResolutionOutcome::NotRun { reason } = &result.extraction.resolution else {
        panic!("resolution ran over an unchanged tree: {:?}", result.extraction.resolution)
    };
    assert!(reason.contains("nothing changed"), "{reason}");
    assert!(!reports.contains(&IndexPhase::Resolving));
    assert_eq!(snapshot(&store), before);
}

#[test]
fn scan_config_low_level_sync_repo_default_reads_no_codegraph_json() {
    let (root, store) = built("sync-repo-scan-config", &FILES);
    std::fs::write(root.join("codegraph.json"), r#"{"exclude":["b.rs"],"extensions":{".tmpl":"typescript",".rs":"python"}}"#).unwrap();
    put(&root, "page.tmpl", "export function page(): void {}\n");
    put(&root, "b.rs", "pub fn helper() {}\npub fn added() {}\n");
    let result = sync_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(result.removed.is_empty(), "the low-level default keeps the zero-config scope: {result:?}");
    assert!(store.file_by_path("b.rs").unwrap().is_some());
    assert!(store.file_by_path("page.tmpl").unwrap().is_none(), "no configured discovery overrides");
    assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().language, ::shared::Language::Rust);
    assert!(!store.nodes_by_name("added").unwrap().is_empty());
}

fn a_id(store: &Store) -> String {
    store.nodes_by_name("a").unwrap()[0].id.clone()
}
