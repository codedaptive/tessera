use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::engine_test_support::{built, put, snapshot};
use super::run_sync::run_sync;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::hash_content;
use ::repo_state::git::fake_vcs::FakeVcs;
use crate::IndexOptions;
use crate::RecordingSearchSink;
use crate::INDEXED_AT_COMMIT_KEY;
use crate::INDEXED_DIRTY_PATHS_KEY;

const A: &str = "pub fn a() {}\n";

/// `a.rs` removed and `new.rs` added since the build, as candidates.
fn scope_of(root: &Path) -> SyncScope {
    std::fs::remove_file(root.join("a.rs")).unwrap();
    put(root, "new.rs", "pub fn n() {}\n");
    let candidates = vec![
        SyncCandidate { path: "a.rs".into(), tracked_hash: Some(hash_content(A)), tracked_stat: None, never_parsed: false, in_scope: true },
        SyncCandidate { path: "new.rs".into(), tracked_hash: None, tracked_stat: None, never_parsed: false, in_scope: true },
    ];
    SyncScope { candidates, files_checked: 2, scanned: None, full: false }
}

#[test]
fn rit_a_sync_cancelled_before_it_starts_writes_nothing_and_tells_the_sidecar_nothing() {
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
fn rit_a_failing_sidecar_is_a_warning_and_the_sync_still_succeeds() {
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
fn rit_with_git_a_partial_sync_keeps_the_stamp_and_records_its_paths_and_failures() {
    let (root, store) = built("run-sync-git", &[("a.rs", A)]);
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "c1", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"c1","paths":[]}"#, 1).unwrap();
    std::fs::create_dir_all(root.join("dir.rs")).unwrap();
    let git = FakeVcs {
        dirty_paths: Box::new(|_| Ok(vec!["new.rs".into()])),
        ..FakeVcs::default()
    };
    let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
    let run =
        SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
    let mut scope = scope_of(&root);
    scope.candidates.push(SyncCandidate { path: "dir.rs".into(), tracked_hash: None, tracked_stat: None, never_parsed: false, in_scope: true });
    let result = run_sync(&run, scope, &mut RecordingSearchSink::default(), &mut |_| {}).unwrap();
    assert_eq!(result.failed, ["dir.rs"]);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("c1"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"c1","paths":["dir.rs","new.rs"]}"#)
    );
}

mod integration {
    use std::path::Path;

    use ::shared::EdgeKind;
    use ::store::Store;
    use ::watcher::ChangeSet;

    use super::super::engine_test_support::{built, put};
    use crate::{sync_paths, IndexOptions, NoSearchSink, ResolutionOutcome, SyncResult};

    const CONFIG_A: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
    const CONFIG_B: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#;
    const CONFIG_STRICT: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]},"strict":true}}"#;
    const LOGGER: &str = "export class Logger { info() {} }\n";

    fn project(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
        built(name, &[
            ("package.json", "{}"),
            ("packages/a/package.json", r#"{"name":"a"}"#),
            ("packages/b/package.json", r#"{"name":"b"}"#),
            ("packages/a/logger.ts", LOGGER),
            ("packages/b/logger.ts", LOGGER),
            ("tsconfig.json", CONFIG_A),
            ("src/use.ts", "import { Logger } from '@project/logger';\nexport function run() {\n const logger = new Logger();\n logger.info();\n}\n"),
        ])
    }

    fn info_targets(store: &Store) -> Vec<(String, String)> {
        let callers: Vec<_> = store.nodes_by_file("src/use.ts").unwrap().into_iter()
            .filter(|node| node.name == "run").collect();
        assert_eq!(callers.len(), 1, "the unchanged caller must be indexed");
        store.edges_out_of(&[&callers[0].id], &[EdgeKind::Calls]).unwrap().into_iter()
            .filter_map(|edge| store.node_by_id(&edge.target).unwrap())
            .filter(|node| node.name == "info")
            .map(|node| (node.file_path, node.qualified_name))
            .collect()
    }

    fn sync_config(root: &Path, store: &Store) -> SyncResult {
        let changes = ChangeSet { changed: vec!["tsconfig.json".into()], ..ChangeSet::default() };
        sync_paths(root, store, &changes, &IndexOptions::default(), None, &mut NoSearchSink, &mut |_| {}, None).unwrap()
    }

    #[test]
    fn zit_config_only_sync_reopens_alias_callers() {
        let (root, store) = project("config-only-alias");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_B);
        let result = sync_config(&root, &store);
        assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
    }

    #[test]
    fn zit_a_config_change_seen_with_resolution_off_waits_for_a_resolving_sync() {
        let (root, store) = project("config-resolve-off");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_B);
        let changes = ChangeSet { changed: vec!["tsconfig.json".into()], ..ChangeSet::default() };
        let options = IndexOptions { resolve: false, ..IndexOptions::default() };
        let result = sync_paths(&root, &store, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        let result = sync_config(&root, &store);
        assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
    }

    #[test]
    fn zit_config_edit_outside_paths_reopens_nothing() {
        let (root, store) = project("config-only-strict");
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        put(&root, "tsconfig.json", CONFIG_STRICT);
        let result = sync_config(&root, &store);
        assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    }
}
