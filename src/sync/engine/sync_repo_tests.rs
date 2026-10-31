use super::engine_test_support::{built, context_of, put, snapshot};
use crate::resolve::context::MemoryContext;
use crate::shared::EdgeKind;
use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;
use crate::sync::{
    index_repo, resolve_pending, sync_repo, IndexOptions, IndexPhase, NoSearchSink, RecordingSearchSink, ResolutionOutcome, SinkCall,
};

const A: &str = "pub fn a() {\n    helper();\n    other();\n}\n";

/// `a.rs` calls `helper` in `b.rs` and `other` in `c.rs`.
const FILES: [(&str, &str); 3] = [("a.rs", A), ("b.rs", "pub fn helper() {}\n"), ("c.rs", "pub fn other() {}\n")];

/// A cold build of `root` as it is now, with `ctx` when given, every row stamped `indexed_at` 1.
fn cold(root: &std::path::Path, ctx: Option<&MemoryContext>) -> Store {
    let store = Store::open_writer(&temp_dir("sync-repo-cold").join("index.db")).unwrap();
    let options = IndexOptions {
        indexed_at: Some(1),
        context: ctx.map(|c| c as _),
        ..IndexOptions::default()
    };
    index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    store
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
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }));
    assert_eq!(snapshot(&store), snapshot(&cold(&root, None)));
    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "d.rs".into(), node_ids: ids("d.rs") },
            SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids("b.rs") },
            SinkCall::RemoveFile { path: "c.rs".into() },
            SinkCall::Commit,
        ]
    );
}

#[test]
fn with_a_context_edges_follow_a_moved_target_and_rebind_from_a_deleted_one() {
    let (root, store) = built("sync-repo-resolve", &FILES);
    resolve_pending(&store, &context_of(&root), None, 100, &mut |_| {}).unwrap();
    assert_eq!(store.edges_out_of(&[&a_id(&store)], &[EdgeKind::Calls]).unwrap().len(), 2, "both calls resolved");

    put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
    put(&root, "c.rs", "");
    put(&root, "d.rs", "pub fn other() {}\n");
    let ctx = context_of(&root);
    let options = IndexOptions { indexed_at: Some(1), context: Some(&ctx), ..IndexOptions::default() };
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert_eq!((result.edges_reattached, result.references_resurrected), (1, 1), "{result:?}");
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran { .. }));
    assert_eq!(snapshot(&store), snapshot(&cold(&root, Some(&ctx))));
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
fn an_unchanged_tree_does_not_resolve_again_even_with_a_context() {
    let (root, store) = built("sync-repo-unchanged-context", &FILES);
    let ctx = context_of(&root);
    let options = IndexOptions { context: Some(&ctx), ..IndexOptions::default() };
    let before = snapshot(&store);
    let mut reports = Vec::new();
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
