use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::location::DATABASE_FILENAME;
use ::store::Store;
use ::index::build_project_index;
use ::index::sync_project_index;
use ::index::IndexOptions;
use ::index::IndexPhase;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

#[test]
fn rit_syncs_an_edit_add_and_removal_and_keeps_a_current_search_stamp() {
    let root = TempDir::new("sync-entry-sync");
    let db = database_path(&root.path);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    std::fs::write(root.join("gone.rs"), "pub fn gone() {}\n").unwrap();
    let options = IndexOptions {
        threads: 1,
        indexed_at: Some(42),
        ..IndexOptions::default()
    };
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "pub fn bravo() {}\n").unwrap();
    std::fs::remove_file(root.join("gone.rs")).unwrap();
    let mut phases = Vec::new();
    let result = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |p| phases.push(p.phase),
        None,
    )
    .unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(
        (result.added, result.modified, result.removed),
        (
            vec!["b.rs".to_string()],
            vec!["a.rs".to_string()],
            vec!["gone.rs".to_string()]
        )
    );
    assert!(phases.contains(&IndexPhase::Storing));
    let store = Store::open_reader(&db).unwrap();
    assert!(!store.nodes_by_name("alpha").unwrap().is_empty());
    assert!(store.nodes_by_name("gone").unwrap().is_empty());
    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(store.revision().unwrap()));
    drop(writer);
    let again = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(again.unchanged, 2);
}

#[test]
fn rit_cancellation_and_sidecar_open_warnings_reach_the_caller() {
    let root = TempDir::new("sync-entry-sync-cancel");
    let db = database_path(&root.path);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let result = sync_project_index(
        &root.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        Some(&AtomicBool::new(true)),
    )
    .unwrap();
    assert!(result.cancelled && !result.success);
    assert!(Store::open_reader(&db)
        .unwrap()
        .file_by_path("b.rs")
        .unwrap()
        .is_none());

    let blocked = TempDir::new("sync-entry-sync-warning");
    let db = database_path(&blocked.path);
    std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
    std::fs::write(blocked.join("a.rs"), "pub fn a() {}\n").unwrap();
    let result = sync_project_index(
        &blocked.path,
        &db,
        &options,
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success);
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].starts_with("search sidecar: open failed"));
}

#[test]
fn rit_pinned_target_sync_reconciles_the_supplied_database_and_its_sidecar() {
    let root = TempDir::new("sync-pinned-sync");
    let home = TempDir::new("sync-pinned-sync-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let options = IndexOptions::default();
    build_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    std::fs::write(root.join("b.rs"), "pub fn b() {}\n").unwrap();
    let result =
        sync_project_index(&root.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.added, ["b.rs"]);
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("b.rs").unwrap().is_some());
    let mut writer = SearchWriter::open(&db).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(store.revision().unwrap()));
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
}

#[test]
fn rit_pinned_target_sidecar_failure_warns_at_the_supplied_database() {
    let root = TempDir::new("sync-pinned-warning");
    let home = TempDir::new("sync-pinned-warning-home");
    let db = home.join(DATABASE_FILENAME);
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    Store::open_writer_with_busy_timeout(&db, Duration::ZERO)
        .unwrap()
        .close()
        .unwrap();
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_sidecar_path(&db)).unwrap();
    let result = sync_project_index(
        &root.path,
        &db,
        &IndexOptions::default(),
        Duration::ZERO,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success);
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].starts_with("search sidecar: open failed"));
    assert!(Store::open_reader(&db)
        .unwrap()
        .file_by_path("a.rs")
        .unwrap()
        .is_some());
    assert!(
        !database_path(&root.path).parent().unwrap().exists(),
        "no database is created where a fresh selection would point"
    );
}
