use super::test_project::project;
use super::{is_foreign_lock_record_with_identity, IndexIdentity, WriterLockInfo};

fn record(root: &str, dir: &str, db: &str) -> WriterLockInfo {
    WriterLockInfo {
        pid: std::process::id(),
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: Some(root.into()),
        dir_id: Some(dir.into()),
        db_id: Some(db.into()),
        pid_start: None,
    }
}

fn selected(dir: &str, db: &str, links: u64) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: links,
    })
}

#[test]
fn selected_db_copied_record_is_foreign_only_against_a_readable_different_identity() {
    let (_tmp, root) = project("selected-foreign-copy", "p");
    let copied = record("/elsewhere", "9:9", "9:8");
    assert!(is_foreign_lock_record_with_identity(&copied, &root, || {
        selected("11:12", "11:13", 1)
    }));
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, || None));
}

#[test]
fn selected_db_a_record_of_this_root_or_of_the_selected_index_is_not_foreign() {
    let (_tmp, root) = project("selected-foreign-ours", "p");
    let real = std::fs::canonicalize(&root).unwrap();
    let here = record(real.to_str().unwrap(), "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&here, &root, || {
        selected("11:12", "11:13", 1)
    }));
    let named = record("/elsewhere", "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&named, &root, || {
        selected("9:9", "9:8", 1)
    }));
}

#[test]
fn selected_db_a_hard_linked_selected_database_shares_its_records() {
    let (_tmp, root) = project("selected-foreign-links", "p");
    let copied = record("/elsewhere", "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, || {
        selected("11:12", "11:13", 2)
    }));
}

#[test]
fn selected_db_a_live_pid_that_started_at_another_time_is_foreign_without_an_identity() {
    let (_tmp, root) = project("selected-foreign-reused", "p");
    let mut reused = WriterLockInfo {
        pid: std::process::id(),
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: Some("another start".into()),
    };
    assert!(is_foreign_lock_record_with_identity(&reused, &root, || None));
    reused.pid_start = None;
    assert!(!is_foreign_lock_record_with_identity(&reused, &root, || None));
}
