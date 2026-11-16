use std::path::Path;

use super::git_state_test_support::{git, store};
use super::{begin_git_index_state, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

const ROOT: &str = "/r";

#[test]
fn rit_a_full_write_clears_both_keys_and_snapshots_head_and_git_status() {
    let (_dir, store) = store("begin-full");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let git = git("head1", Some(&["new.rs"]));
    let snapshot = begin_git_index_state(&store, &git, Path::new(ROOT), true, 2).unwrap();
    let expected = GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec!["new.rs".into()]) };
    assert_eq!(snapshot, expected);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(""));
    assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(), Some(""));
}

#[test]
fn rit_a_partial_write_keeps_the_stamp_and_stores_the_prior_set_with_git_status_first() {
    let (_dir, store) = store("begin-partial");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let git = git("head1", Some(&["new.rs", "kept.rs"]));
    let snapshot = begin_git_index_state(&store, &git, Path::new(ROOT), false, 2).unwrap();
    assert_eq!(snapshot.dirty, Some(vec!["kept.rs".into(), "new.rs".into()]));
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("old"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["kept.rs","new.rs"]}"#)
    );
}

#[test]
fn rit_a_partial_write_without_a_trusted_prior_set_clears_both_keys() {
    let (_dir, store) = store("begin-untrusted");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    let snapshot = begin_git_index_state(&store, &git("h", Some(&["a.rs"])), Path::new(ROOT), false, 2).unwrap();
    assert_eq!(snapshot.dirty, Some(vec!["a.rs".into()]));
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(""));
}

#[test]
fn rit_outside_git_the_snapshot_has_no_dirty_set() {
    let (_dir, store) = store("begin-no-git");
    let snapshot = begin_git_index_state(&store, &git("h", None), Path::new(ROOT), true, 2).unwrap();
    assert_eq!(snapshot, GitIndexSnapshot { head: String::new(), stamp: String::new(), dirty: None });
}
