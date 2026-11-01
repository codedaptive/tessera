//! `is_wal_database`: the header decides; nothing is written.

use crate::store::database::base::is_wal_database::is_wal_database;
use crate::store::database::test_store::writer;
use crate::store::database::StoreError;
use crate::store::test_dir::TestDir;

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
    assert!(is_wal_database(store.path()).expect("read"));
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
        assert!(!is_wal_database(&path).expect("read"), "{name}");
        assert_eq!(
            std::fs::read(&path).expect("read back"),
            bytes,
            "{name} changed"
        );
    }
}

#[test]
fn a_file_that_cannot_be_opened_is_unreadable() {
    let dir = TestDir::new("wal-unreadable");
    // A folder where the file should be: reading it as a file fails (EISDIR on macOS and Linux).
    std::fs::create_dir(dir.join("db")).expect("mkdir");
    assert!(matches!(
        is_wal_database(&dir.join("db")),
        Err(StoreError::Unreadable { .. })
    ));
}
