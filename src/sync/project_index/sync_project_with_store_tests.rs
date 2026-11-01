use std::time::Duration;

use super::{open_hold_search, sync_project_with_store};
use crate::shared::test_support::TempDir;
use crate::store::location::database_path;
use crate::store::{Store, StoreError};
use crate::sync::{build_project_index, ChangeSet, IndexOptions};
use crate::tools::search::corpus::search_sidecar_path;

#[test]
fn a_partial_sync_keeps_the_writer_and_the_unmentioned_files_for_a_full_sync() {
    let root = TempDir::new("sync-entry-held");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let db = database_path(&root.path);
    let store = Store::open_writer(&db).unwrap();
    let mut search = None;
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "pub fn bravo() {}\n").unwrap();
    let changes = ChangeSet {
        changed: vec!["a.rs".into()],
        ..ChangeSet::default()
    };
    let partial = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &changes,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(
        (partial.modified, partial.added),
        (vec!["a.rs".to_string()], Vec::<String>::new())
    );
    assert!(store.file_by_path("b.rs").unwrap().is_none());
    assert!(search.is_some());
    // A mismatched revision paired with an empty corpus distinguishes reuse from reopening/checking.
    let writer = search.as_mut().unwrap();
    writer.rebuild(&[]).unwrap();
    writer.stamp(store.revision().unwrap() + 1).unwrap();
    let empty = ChangeSet::default();
    let unchanged = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &empty,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(unchanged.files_checked, 0);
    assert_eq!(
        search.as_mut().unwrap().stamped().unwrap(),
        Some(store.revision().unwrap() + 1),
        "writer reused without startup check"
    );
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let result = sync_project_with_store(
        &root.path,
        &store,
        &mut search,
        &full,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(result.added, ["b.rs"]);
    assert_eq!(
        search.as_mut().unwrap().stamped().unwrap(),
        Some(store.revision().unwrap())
    );
    assert!(
        store.file_by_path("a.rs").unwrap().is_some(),
        "borrowed store remains open"
    );
}

#[test]
fn a_store_error_discards_the_writer_and_preserves_the_typed_cause() {
    let root = TempDir::new("sync-entry-held-error");
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let db = database_path(&root.path);
    let reader = Store::open_reader(&db).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let mut search = open_hold_search(&reader, &db).0;
    let full = ChangeSet {
        full_rescan: true,
        ..ChangeSet::default()
    };
    let error = sync_project_with_store(
        &root.path,
        &reader,
        &mut search,
        &full,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap_err();
    assert!(matches!(error.error, StoreError::ReadOnly));
    assert!(error.warnings.is_empty());
    assert!(search.is_none());
    assert!(!search_sidecar_path(&db).exists());
    assert!(reader.file_by_path("a.rs").unwrap().is_some());
}
