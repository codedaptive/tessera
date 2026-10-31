use std::sync::atomic::AtomicBool;

use super::index_test_support::write;
use super::{index_repo, IndexOptions, IndexPhase, IndexProgress, ResolutionOutcome};
use crate::store::Store;
use crate::sync::git::fake_git::temp_dir;

#[test]
fn a_store_write_that_fails_ends_the_build_with_its_error() {
    let (root, writer) = project("index-repo-write-fails");
    let path = writer.path().to_path_buf();
    drop(writer);
    let reader = Store::open_reader(&path).unwrap();
    let outcome = index_repo(&root, &reader, &IndexOptions::default(), &mut |_| {}, None);
    assert!(outcome.is_err(), "a reader cannot be written: {outcome:?}");
}

/// A folder outside any git repository (discovery walks it), with two good Rust files and one the kernel defers.
fn project(name: &str) -> (std::path::PathBuf, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    write(&root, "src/a.rs", "pub fn a() { b(); }\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    write(&root, "src/broken.rs", "fn broken( {\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (root, store)
}

#[test]
fn builds_every_file_and_counts_each_outcome() {
    let (root, store) = project("index-repo-build");
    let options = IndexOptions {
        threads: 2,
        indexed_at: Some(42),
        ..IndexOptions::default()
    };
    let mut reports: Vec<IndexProgress> = Vec::new();
    let result = index_repo(&root, &store, &options, &mut |p| reports.push(p.clone()), None).unwrap();
    assert!(result.success && !result.cancelled);
    assert_eq!(result.files_discovered, 3);
    assert_eq!(
        (result.files_indexed, result.files_errored, result.files_skipped),
        (2, 1, 0)
    );
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].code.as_deref(), Some("kernel_defer"));
    let counts = store.counts().unwrap();
    assert_eq!(counts.files, 3, "the deferred file is recorded too");
    assert_eq!(
        (counts.nodes, counts.edges),
        (result.nodes_created, result.edges_created)
    );
    assert_eq!(counts.pending_references, result.references_stored);
    assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }));
    assert!(store.all_files().unwrap().iter().all(|f| f.indexed_at == 42));
    assert_eq!(reports.first().map(|p| p.phase), Some(IndexPhase::Scanning));
    let parsed: Vec<_> = reports.iter().filter(|p| p.phase == IndexPhase::Parsing).collect();
    let files: Vec<_> = parsed.iter().map(|p| p.current_file.clone().unwrap()).collect();
    assert_eq!(files, vec!["src/a.rs", "src/b.rs", "src/broken.rs"], "discovery order");
    assert_eq!(
        reports
            .iter()
            .filter(|p| p.phase == IndexPhase::Storing)
            .last()
            .map(|p| p.current),
        Some(3)
    );
}

#[test]
fn several_files_per_transaction_store_the_same_rows() {
    let (root, one_by_one) = project("index-repo-one");
    let (_, batched) = project("index-repo-batched");
    let single = IndexOptions {
        indexed_at: Some(7),
        ..IndexOptions::default()
    };
    let grouped = IndexOptions {
        indexed_at: Some(7),
        files_per_batch: 2,
        ..IndexOptions::default()
    };
    index_repo(&root, &one_by_one, &single, &mut |_| {}, None).unwrap();
    index_repo(&root, &batched, &grouped, &mut |_| {}, None).unwrap();
    assert_eq!(one_by_one.all_files().unwrap(), batched.all_files().unwrap());
    assert_eq!(
        one_by_one.nodes_by_file("src/a.rs").unwrap(),
        batched.nodes_by_file("src/a.rs").unwrap()
    );
}

#[test]
fn a_cancelled_build_stops_and_does_not_resolve() {
    let (root, store) = project("index-repo-cancel");
    let cancel = AtomicBool::new(true);
    let options = IndexOptions {
        threads: 1,
        window: 1,
        ..IndexOptions::default()
    };
    let result = index_repo(&root, &store, &options, &mut |_| {}, Some(&cancel)).unwrap();
    assert!(result.cancelled && !result.success);
    assert_eq!(
        result.files_indexed + result.files_errored,
        1,
        "the file handed over is kept, no more"
    );
    assert_eq!(store.counts().unwrap().files, 1);
    let ResolutionOutcome::NotRun { reason } = result.resolution else {
        panic!("resolution ran")
    };
    assert!(reason.contains("cancelled"));
}

#[test]
fn with_a_context_resolution_runs_after_the_writes() {
    let (root, store) = project("index-repo-resolve");
    let ctx = crate::resolve::context::MemoryContext::default();
    let options = IndexOptions {
        context: Some(&ctx),
        ..IndexOptions::default()
    };
    let result = index_repo(&root, &store, &options, &mut |_| {}, None).unwrap();
    let ResolutionOutcome::Ran { references, .. } = result.resolution else {
        panic!("resolution did not run")
    };
    assert_eq!(references, result.references_stored);
}
