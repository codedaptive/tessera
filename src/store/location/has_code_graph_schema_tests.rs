//! Memo keys contain the full path, mtime and size, without holding SQLite handles.

use super::{database_path, is_initialized};
use crate::store::test_dir::TestDir;
use rusqlite::Connection;
use std::path::Path;
use std::time::SystemTime;

fn sqlite_file(path: &Path, sql: &str, stamp: SystemTime) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    Connection::open(path).unwrap().execute_batch(sql).unwrap();
    // Fixtures are closed before changing their metadata; no live SQLite lock can be lost.
    std::fs::File::open(path)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
}

#[test]
fn unchanged_keys_are_reused_and_path_mtime_and_size_each_change_the_answer() {
    let root = TestDir::new("schema-memo");
    let other = TestDir::new("schema-memo-other");
    let path = database_path(root.path());
    let schema = database_path(other.path());
    let stamp = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    sqlite_file(&path, "CREATE TABLE fixture(x); DROP TABLE fixture;", stamp);
    sqlite_file(&schema, "CREATE TABLE nodes(x)", stamp);
    assert_eq!(
        std::fs::metadata(&path).unwrap().len(),
        std::fs::metadata(&schema).unwrap().len()
    );
    assert!(!is_initialized(root.path()));
    assert!(
        is_initialized(other.path()),
        "same mtime and size, distinct path"
    );
    std::fs::copy(&schema, &path).unwrap();
    std::fs::File::open(&path)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    assert!(
        !is_initialized(root.path()),
        "unchanged key reuses the memo"
    );
    let later = stamp + std::time::Duration::from_secs(1);
    std::fs::File::open(&path)
        .unwrap()
        .set_modified(later)
        .unwrap();
    assert!(
        is_initialized(root.path()),
        "mtime invalidates equal-size contents"
    );
    std::fs::write(&path, vec![b'x'; 4096]).unwrap();
    std::fs::File::open(&path)
        .unwrap()
        .set_modified(later)
        .unwrap();
    assert!(
        !is_initialized(root.path()),
        "size invalidates equal-mtime contents"
    );
}
