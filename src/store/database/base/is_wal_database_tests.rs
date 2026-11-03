//! `is_wal_database`: SQLite reports existing WAL status without changing the main database file.

use crate::store::database::base::is_wal_database::is_wal_database;
use crate::store::database::test_store::writer;
use crate::store::database::StoreError;
use crate::store::test_dir::TestDir;
use std::time::Duration;

/// A 100-byte SQLite header with the given format versions.
fn header(versions: u8) -> Vec<u8> {
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.resize(100, 0);
    bytes[18] = versions;
    bytes[19] = versions;
    bytes
}

#[test]
fn a_store_file_is_wal() {
    let (_dir, store) = writer("wal-store");
    assert!(is_wal_database(store.path(), Duration::ZERO).expect("read"));
}

#[test]
fn an_empty_file_a_rollback_journal_file_and_other_bytes_are_not() {
    let dir = TestDir::new("wal-not");
    for (name, bytes) in [
        ("empty", Vec::new()),
        ("rollback", header(1)),
        ("text", b"hello".to_vec()),
    ] {
        let path = dir.join(name);
        std::fs::write(&path, &bytes).expect("write");
        assert!(!is_wal_database(&path, Duration::ZERO).expect("read"), "{name}");
        assert_eq!(
            std::fs::read(&path).expect("read back"),
            bytes,
            "{name} changed"
        );
    }
}

#[test]
fn a_real_rollback_database_is_not_wal_and_is_unchanged() {
    let dir = TestDir::new("wal-real-rollback");
    let path = dir.join("rollback.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE fixture(x); INSERT INTO fixture VALUES (1);")
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert!(!is_wal_database(&path, Duration::ZERO).unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    assert!(!dir.join("rollback.db-wal").exists());
    assert!(!dir.join("rollback.db-shm").exists());
}

#[test]
fn a_malformed_wal_looking_file_is_refused_as_version_zero() {
    use crate::store::Store;
    use rusqlite::{Connection, ErrorCode, OpenFlags};

    let dir = TestDir::new("wal-malformed");
    let path = dir.join("malformed.db");
    std::fs::write(&path, header(2)).unwrap();
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::SchemaVersion {
            found: 0,
            expected: 1
        })
    ));
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let error = connection
        .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
        .unwrap_err();
    assert_eq!(error.sqlite_error_code(), Some(ErrorCode::NotADatabase));
}

#[test]
fn a_corrupt_wal_database_is_refused_as_version_zero_without_changes() {
    use crate::store::Store;
    use rusqlite::{Connection, ErrorCode, OpenFlags};

    let dir = TestDir::new("wal-corrupt");
    let path = dir.join("corrupt.db");
    drop(Store::open_writer(&path).unwrap());
    let mut bytes = std::fs::read(&path).unwrap();
    // Page one's b-tree begins after the 100-byte database header; zero is not a b-tree page type.
    bytes[100] = 0;
    std::fs::write(&path, &bytes).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::SchemaVersion {
            found: 0,
            expected: 1
        })
    ));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    // A damaged WAL-format file may also need SQLite-managed sidecars for safe inspection.
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let name = entry.unwrap().file_name();
        assert!(
            ["corrupt.db", "corrupt.db-wal", "corrupt.db-shm"].contains(&name.to_str().unwrap())
        );
    }
    // Verify the numeric corruption fixture only after measuring the public opener's effects.
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let error = connection
        .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
        .unwrap_err();
    assert_eq!(error.sqlite_error_code(), Some(ErrorCode::DatabaseCorrupt));
}

#[test]
fn a_file_that_cannot_be_opened_is_unreadable() {
    let dir = TestDir::new("wal-unreadable");
    // A folder where the file should be: reading it as a file fails (EISDIR on macOS and Linux).
    std::fs::create_dir(dir.join("db")).expect("mkdir");
    assert!(matches!(
        is_wal_database(&dir.join("db"), Duration::ZERO),
        Err(StoreError::Unreadable { .. })
    ));
}
