use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::engine_test_support::{built, put, snapshot};
use super::run_sync::run_sync;
use super::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::extract::hash_content;
use crate::sync::git::fake_git::FakeGit;
use crate::sync::{GitAnswer, IndexOptions, RecordingSearchSink, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

const A: &str = "pub fn a() {}\n";

/// `a.rs` removed and `new.rs` added since the build, as candidates.
fn scope_of(root: &Path) -> SyncScope {
    std::fs::remove_file(root.join("a.rs")).unwrap();
    put(root, "new.rs", "pub fn n() {}\n");
    let candidates = vec![
        SyncCandidate { path: "a.rs".into(), tracked_hash: Some(hash_content(A)), tracked_stat: None, in_scope: true },
        SyncCandidate { path: "new.rs".into(), tracked_hash: None, tracked_stat: None, in_scope: true },
    ];
    SyncScope { candidates, files_checked: 2, scanned: None, full: false }
}

#[test]
fn a_sync_cancelled_before_it_starts_writes_nothing_and_tells_the_sidecar_nothing() {
    let (root, store) = built("run-sync-cancelled", &[("a.rs", A)]);
    let before = snapshot(&store);
    let options = IndexOptions::default();
    let cancel = AtomicBool::new(true);
    let started = Instant::now();
    let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: Some(&cancel), started };
    let mut sink = RecordingSearchSink::default();
    let result = run_sync(&run, scope_of(&root), &mut sink, &mut |_| {}).unwrap();
    assert!(result.cancelled && !result.success);
    assert!(result.removed.is_empty());
    assert_eq!(result.added, ["new.rs"], "found, not written");
    assert_eq!(snapshot(&store), before);
    assert!(sink.calls.is_empty());
}

#[test]
fn a_cancelled_named_sync_with_a_modified_file_keeps_the_store_unchanged() {
    let (root, store) = built("run-sync-cancelled-modified", &[("a.rs", A), ("gone.rs", "pub fn gone() {}\n")]);
    let before = snapshot(&store);
    let record = store.file_by_path("a.rs").unwrap().unwrap();
    put(&root, "a.rs", "pub fn a() {}\npub fn changed() {}\n");
    put(&root, "gone.rs", "");
    let scope = SyncScope {
        candidates: vec![
            SyncCandidate {
                path: "a.rs".into(),
                tracked_hash: Some(record.content_hash),
                tracked_stat: Some(crate::extract::SourceStat { size: record.size, modified_at: record.modified_at }),
                in_scope: true,
            },
            SyncCandidate {
                path: "gone.rs".into(),
                tracked_hash: Some(hash_content("pub fn gone() {}\n")),
                tracked_stat: None,
                in_scope: true,
            },
        ],
        files_checked: 2,
        scanned: None,
        full: false,
    };
    let options = IndexOptions::default();
    let cancel = AtomicBool::new(true);
    let run = SyncRun {
        root: &root, store: &store, options: &options, indexed_at: 2,
        cancel: Some(&cancel), started: Instant::now(),
    };
    let mut sink = RecordingSearchSink::default();
    let result = run_sync(&run, scope, &mut sink, &mut |_| {}).unwrap();
    assert!(result.cancelled && !result.success);
    assert_eq!(result.modified, ["a.rs"], "the size-changing edit must not pass the stat prefilter");
    assert!(result.removed.is_empty());
    assert_eq!(result.extraction.files_indexed, 0);
    assert_eq!(snapshot(&store), before);
    assert!(sink.calls.is_empty());
}

#[test]
fn a_failing_sidecar_is_a_warning_and_the_sync_still_succeeds() {
    let (root, store) = built("run-sync-sink-fails", &[("a.rs", A)]);
    let options = IndexOptions::default();
    let run =
        SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let result = run_sync(&run, scope_of(&root), &mut sink, &mut |_| {}).unwrap();
    assert!(result.success);
    assert_eq!((result.added.clone(), result.removed.clone()), (vec!["new.rs".to_string()], vec!["a.rs".to_string()]));
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    assert!(store.file_by_path("a.rs").unwrap().is_none() && store.file_by_path("new.rs").unwrap().is_some());
}

#[test]
fn with_git_a_partial_sync_keeps_the_stamp_and_records_its_paths_and_failures() {
    let (root, store) = built("run-sync-git", &[("a.rs", A)]);
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "c1", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"c1","paths":[]}"#, 1).unwrap();
    std::fs::create_dir_all(root.join("dir.rs")).unwrap();
    let git = FakeGit::new(|_: &Path, args: &[&str]| match args.first() {
        Some(&"status") => GitAnswer::Ok("? new.rs".into()),
        _ => GitAnswer::Ok(String::new()),
    });
    let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
    let run =
        SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
    let mut scope = scope_of(&root);
    scope.candidates.push(SyncCandidate { path: "dir.rs".into(), tracked_hash: None, tracked_stat: None, in_scope: true });
    let result = run_sync(&run, scope, &mut RecordingSearchSink::default(), &mut |_| {}).unwrap();
    assert_eq!(result.failed, ["dir.rs"]);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("c1"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"c1","paths":["dir.rs","new.rs"]}"#)
    );
}
