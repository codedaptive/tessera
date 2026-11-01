use super::engine_test_support::{built, put, snapshot};
use crate::shared::EdgeKind;
use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;
use crate::sync::{
    index_repo, sync_repo, IndexOptions, IndexPhase, NoSearchSink, RecordingSearchSink, ResolutionOutcome, SinkCall,
    SyncResult,
};

const A: &str = "pub fn a() {\n    helper();\n    other();\n}\n";

/// `a.rs` calls `helper` in `b.rs` and `other` in `c.rs`.
const FILES: [(&str, &str); 3] = [("a.rs", A), ("b.rs", "pub fn helper() {}\n"), ("c.rs", "pub fn other() {}\n")];

/// A cold build of `root` as it is now, resolved, every row stamped `indexed_at` 1.
fn cold(root: &std::path::Path) -> Store {
    let store = Store::open_writer(&temp_dir("sync-repo-cold").join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    store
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
    let options = IndexOptions { indexed_at: Some(1), ..IndexOptions::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!((result.added.clone(), result.modified.clone(), result.removed.clone()), (
        vec!["d.rs".to_string()],
        vec!["b.rs".to_string()],
        vec!["c.rs".to_string()]
    ));
    assert_eq!((result.files_checked, result.unchanged), (3, 1));
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)));
    assert_eq!(snapshot(&store), snapshot(&cold(&root)));
    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "d.rs".into(), node_ids: ids("d.rs") },
            SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids("b.rs") },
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
    let result = sync(&root, &store);
    assert_eq!((result.edges_reattached, result.references_resurrected), (1, 1), "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("{:?}", result.extraction.resolution)
    };
    // The cold build's resolved rows were deleted, so only the resurrected call to `other` is tried again.
    assert_eq!((run.stats.total, run.deleted, run.parked), (1, 1, 0), "{run:?}");
    assert_eq!(run.counts.pending_references, 0);
    assert_eq!(snapshot(&store), snapshot(&cold(&root)));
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
    assert_eq!((run.stats.total, run.deleted), (2, 2), "both calls of a.rs tried and resolved: {run:?}");
    assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2);
    assert_eq!(snapshot(&store), snapshot(&cold(&root)));
}

#[test]
fn with_resolution_off_the_synced_references_stay_pending() {
    let (root, store) = built("sync-repo-off", &FILES);
    put(&root, "a.rs", &format!("// edited\n{A}"));
    let options = IndexOptions { indexed_at: Some(1), resolve: false, ..IndexOptions::default() };
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }));
    assert_eq!(store.counts().unwrap().pending_references, 2);
}

#[test]
fn an_unchanged_tree_does_no_work() {
    let (root, store) = built("sync-repo-unchanged", &[("a.rs", A)]);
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

fn a_id(store: &Store) -> String {
    store.nodes_by_name("a").unwrap()[0].id.clone()
}
