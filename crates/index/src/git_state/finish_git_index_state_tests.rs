use std::path::Path;

use super::git_state_test_support::{git, store};
use super::{finish_git_index_state, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

fn snapshot(dirty: Option<&[&str]>) -> GitIndexSnapshot {
    let dirty = dirty.map(|d| d.iter().map(|p| p.to_string()).collect());
    GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty }
}

#[test]
fn a_full_write_stamps_head_and_stores_the_sorted_union() {
    let (_dir, store) = store("finish-full");
    let git = git("head2", "", Some("? z.rs\0? b.rs"));
    let retries = ["failed.rs".to_string()];
    finish_git_index_state(&store, &git, Path::new("/r"), &snapshot(Some(&["b.rs", "a.rs"])), true, &retries, 3)
        .unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("head1"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"head1","paths":["a.rs","b.rs","failed.rs","z.rs"]}"#)
    );
}

#[test]
fn a_partial_write_keeps_the_stamp_it_started_with() {
    let (_dir, store) = store("finish-partial");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    finish_git_index_state(&store, &git("h", "", Some("")), Path::new("/r"), &snapshot(Some(&["a.rs"])), false, &[], 3)
        .unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("old"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["a.rs"]}"#)
    );
}

#[test]
fn without_a_dirty_set_or_a_git_answer_nothing_is_recorded() {
    let (_dir, store) = store("finish-nothing");
    finish_git_index_state(&store, &git("h", "", Some("")), Path::new("/r"), &snapshot(None), true, &[], 3).unwrap();
    finish_git_index_state(&store, &git("h", "", None), Path::new("/r"), &snapshot(Some(&["a.rs"])), true, &[], 3)
        .unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), None);
    assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), None);
}
