use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use crate::sync::git::fake_git::temp_dir;

#[test]
fn a_source_edit_joins_the_burst_and_arms_the_quick_window() {
    let root = temp_dir("change-source");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let now = Instant::now();
    state.handle_change("src/a.rs", false, now);
    assert_eq!(state.pending.paths.get("src/a.rs"), Some(&false));
    assert_eq!(state.flush_at, Some(now + Duration::from_millis(300)));
    assert!(!state.pending.full_rescan);
}

#[test]
fn ignored_and_existing_non_source_paths_schedule_nothing() {
    let root = temp_dir("change-ignored");
    std::fs::write(root.join("notes.txt"), "").unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let now = Instant::now();
    for rel in ["notes.txt", "node_modules/x/index.js", ".codegraph/tessera.db-journal", ".git/index"] {
        state.handle_change(rel, false, now);
    }
    assert!(state.pending.paths.is_empty());
    assert_eq!(state.flush_at, None);
}

#[test]
fn a_gone_non_source_path_may_have_been_a_folder_so_it_asks_for_a_rescan() {
    let root = temp_dir("change-removed-dir");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    state.handle_change("src/old-module", false, Instant::now());
    assert!(state.pending.full_rescan);
    assert!(state.pending.paths.is_empty());
    assert!(state.flush_at.is_some());
}

#[test]
fn a_scope_file_rebuilds_the_scope_and_asks_for_a_rescan() {
    let root = temp_dir("change-scope");
    let (mut state, _) = state_for(&root, Duration::from_millis(2000));
    let now = Instant::now();
    state.handle_change("gen/a.rs", false, now);
    assert_eq!(state.pending.paths.len(), 1, "in scope before the .gitignore edit");
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    state.handle_change(".gitignore", false, now);
    assert!(state.pending.full_rescan);
    assert!(state.tree_refresh_at.is_some());
    state.handle_change("gen/b.rs", false, now);
    assert!(!state.pending.paths.contains_key("gen/b.rs"), "out of scope after it");
}
