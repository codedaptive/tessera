//! A sync whose only change is `tsconfig.json` reopens the callers its path aliases bind: a TypeScript project whose
//! `@project/*` alias points at `packages/a`, cold-built, then synced with the alias moved to `packages/b`, rebinds
//! the unchanged caller's `info` call to `packages/b/logger.ts`. A change seen with resolution off waits for the next
//! resolving sync, and an edit outside `paths` (a `strict` flag) reopens nothing and runs no resolution.
//! Joins a cold build (`built`), a sync (`sync_paths`), the resolve lane's module config and the store.

use std::path::Path;

use ::index::engine::engine_test_support::{built, put};
use ::index::{sync_paths, IndexOptions, NoSearchSink, ResolutionOutcome, SyncResult};
use ::shared::EdgeKind;
use ::store::Store;
use ::watcher::ChangeSet;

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
fn rit_config_only_sync_reopens_alias_callers() {
    let (root, store) = project("config-only-alias");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_B);
    let result = sync_config(&root, &store);
    assert_eq!(info_targets(&store), [("packages/b/logger.ts".into(), "Logger::info".into())]);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.extraction.resolution);
}

#[test]
fn rit_a_config_change_seen_with_resolution_off_waits_for_a_resolving_sync() {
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
fn rit_config_edit_outside_paths_reopens_nothing() {
    let (root, store) = project("config-only-strict");
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
    put(&root, "tsconfig.json", CONFIG_STRICT);
    let result = sync_config(&root, &store);
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.extraction.resolution);
    assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
}
