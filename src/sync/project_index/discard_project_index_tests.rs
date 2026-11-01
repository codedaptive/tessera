use std::time::Duration;

use crate::shared::test_support::TempDir;
use crate::store::location::database_path;
use crate::sync::{build_project_index, discard_project_index, sync_project_index, IndexOptions};
use crate::tools::search::corpus::search_sidecar_path;

#[test]
fn discards_database_wal_and_every_search_tier_before_a_fresh_build() {
    let root = TempDir::new("sync-entry-discard");
    let source = root.join("a.rs");
    std::fs::write(&source, "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    sync_project_index(&root.path, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    let db = database_path(&root.path);
    assert!(search_sidecar_path(&db).is_file());
    assert_eq!(discard_project_index(&root.path).unwrap(), None);
    assert_eq!(std::fs::read_dir(db.parent().unwrap()).unwrap().count(), 0);
    assert!(source.is_file());
    assert_eq!(discard_project_index(&root.path).unwrap(), None);
    let fresh =
        build_project_index(&root.path, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(fresh.success && fresh.warnings.is_empty());
    assert_eq!(fresh.files_indexed, 2);
}

#[test]
fn a_database_removal_error_does_not_touch_the_sidecar() {
    let root = TempDir::new("sync-entry-discard-store-error");
    let db = database_path(&root.path);
    std::fs::create_dir_all(&db).unwrap();
    let sidecar = search_sidecar_path(&db);
    std::fs::write(&sidecar, "unchanged-sidecar").unwrap();
    assert!(discard_project_index(&root.path).is_err());
    assert_eq!(
        std::fs::read_to_string(sidecar).unwrap(),
        "unchanged-sidecar"
    );
}

#[test]
fn an_unopenable_sidecar_warns_after_the_database_is_removed() {
    let root = TempDir::new("sync-entry-discard-warning");
    let db = database_path(&root.path);
    std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
    std::fs::write(&db, "index").unwrap();
    let warning = discard_project_index(&root.path).unwrap().unwrap();
    assert!(
        warning.starts_with("search sidecar: open failed"),
        "{warning}"
    );
    assert!(!db.exists());
    assert!(search_sidecar_path(&db).is_dir());
}

#[test]
fn a_missing_index_needs_no_directory_or_lock_files() {
    let root = TempDir::new("sync-entry-discard-missing");
    assert_eq!(discard_project_index(&root.path).unwrap(), None);
    assert_eq!(std::fs::read_dir(&root.path).unwrap().count(), 0);
}
