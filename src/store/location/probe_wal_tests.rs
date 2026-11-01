//! The read-only WAL question neither creates an index nor changes its format or contents.

use super::probe_wal::probe_wal;
use crate::store::test_dir::TestDir;
use crate::store::Store;
use rusqlite::Connection;

#[test]
fn a_closed_store_is_already_wal_and_its_file_is_unchanged() {
    let dir = TestDir::new("probe-wal-store");
    let path = dir.join("store.db");
    drop(Store::open_writer(&path).unwrap());
    let before = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert!(probe_wal(&path).unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    // SQLite may create its own WAL/shared-memory sidecars while preserving the main file.
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let name = entry.unwrap().file_name();
        assert!(["store.db", "store.db-wal", "store.db-shm"].contains(&name.to_str().unwrap()));
    }
}

#[test]
fn rollback_empty_foreign_and_invalid_files_are_not_changed_or_switched_to_wal() {
    let dir = TestDir::new("probe-wal-refused");
    let mut invalid = b"SQLite format 3\0".to_vec();
    invalid.resize(100, 0);
    invalid[18..20].copy_from_slice(&[1, 1]);
    for (name, bytes) in [
        ("empty.db", Vec::new()),
        ("foreign.db", b"foreign bytes".to_vec()),
        ("invalid.db", invalid),
    ] {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
    let rollback = dir.join("rollback.db");
    Connection::open(&rollback)
        .unwrap()
        .execute_batch("CREATE TABLE fixture(x); INSERT INTO fixture VALUES (1);")
        .unwrap();
    for name in ["empty.db", "foreign.db", "invalid.db", "rollback.db"] {
        let path = dir.join(name);
        let before = std::fs::read(&path).unwrap();
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        assert!(!probe_wal(&path).unwrap(), "{name}");
        assert_eq!(std::fs::read(&path).unwrap(), before, "{name}");
        assert_eq!(
            std::fs::metadata(&path).unwrap().modified().unwrap(),
            modified,
            "{name}"
        );
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 4);
}

#[test]
fn contention_is_a_retryable_kit_error_not_an_unreadable_file() {
    let dir = TestDir::new("probe-wal-busy");
    let path = dir.join("exclusive.db");
    let exclusive = Connection::open(&path).unwrap();
    exclusive
        .execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA locking_mode=EXCLUSIVE; CREATE TABLE fixture(x); BEGIN EXCLUSIVE;",
        )
        .unwrap();
    let error =
        probe_wal(&path).expect_err("an exclusive connection prevents inspecting WAL status");
    assert!(matches!(error, crate::store::StoreError::Kit(_)));
    assert!(error.is_busy());
}

#[test]
fn missing_and_directory_paths_fail_without_creating_a_database() {
    let dir = TestDir::new("probe-wal-missing");
    let path = dir.join("missing.db");
    assert!(probe_wal(&path).is_err());
    assert!(!path.exists());
    let nested = dir.join("missing-parent/index.db");
    assert!(probe_wal(&nested).is_err());
    assert!(!dir.join("missing-parent").exists());
    assert!(probe_wal(dir.path()).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
