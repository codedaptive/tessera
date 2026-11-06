//! `Store::open_reader`: no file is no index; a file that is not a store is refused untouched; a store reads.

use crate::database::test_store::reference;
use crate::database::test_store::seeded;
use crate::database::Store;
use crate::database::StoreBatch;
use crate::database::StoreError;
use crate::test_dir::TestDir;

#[test]
fn a_missing_file_is_no_index_and_is_not_created() {
    let dir = TestDir::new("reader-missing");
    let path = dir.join("tessera.db");
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::NoIndex { .. })
    ));
    assert!(!path.exists());
}

#[test]
fn a_file_that_is_not_a_wal_database_is_version_zero_and_stays_as_it_was() {
    let dir = TestDir::new("reader-foreign");
    let mut rollback = b"SQLite format 3\0".to_vec();
    rollback.resize(100, 0);
    rollback[18] = 1;
    rollback[19] = 1;
    for (name, bytes) in [("empty.db", Vec::new()), ("rollback.db", rollback)] {
        let path = dir.join(name);
        std::fs::write(&path, &bytes).expect("write");
        assert!(matches!(
            Store::open_reader(&path),
            Err(StoreError::SchemaVersion {
                found: 0,
                expected: 1
            })
        ));
        assert_eq!(
            std::fs::read(&path).expect("read back"),
            bytes,
            "{name} changed"
        );
    }
}

#[test]
fn a_real_rollback_database_is_refused_without_file_or_sidecar_changes() {
    let dir = TestDir::new("reader-rollback");
    let path = dir.join("rollback.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE fixture(x); INSERT INTO fixture VALUES (1);")
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::SchemaVersion {
            found: 0,
            expected: 1
        })
    ));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn a_file_without_read_permission_is_unreadable() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TestDir::new("reader-permission");
    let path = dir.join("unreadable.db");
    std::fs::write(&path, b"not SQLite").unwrap();
    let permissions = std::fs::metadata(&path).unwrap().permissions();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0)).unwrap();
    let result = Store::open_reader(&path);
    std::fs::set_permissions(&path, permissions).unwrap();
    assert!(matches!(result, Err(StoreError::Unreadable { .. })));
    assert_eq!(std::fs::read(&path).unwrap(), b"not SQLite");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

// Linux permits this fixture; macOS filesystems reject the name before a reader can open it.
#[cfg(target_os = "linux")]
#[test]
fn a_wal_database_at_a_non_utf8_path_keeps_the_invalid_path_error() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let dir = TestDir::new("reader-non-utf8");
    let original = dir.join("original.db");
    drop(Store::open_writer(&original).unwrap());
    let path = dir
        .path()
        .join(OsString::from_vec(b"invalid-\xff.db".to_vec()));
    std::fs::rename(&original, &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    assert!(matches!(
        Store::open_reader(&path),
        Err(StoreError::InvalidPath { .. })
    ));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn reads_what_the_writer_committed_and_refuses_every_write() {
    let (_dir, writer) = seeded("reader-reads");
    let reader = Store::open_reader(writer.path()).expect("open a reader");
    assert_eq!(reader.counts().expect("counts").nodes, 3);
    let references = [reference("a1", "x", "a.ts")];
    let batch = StoreBatch {
        references: &references,
        ..StoreBatch::default()
    };
    assert!(matches!(
        reader.write_batch(&batch),
        Err(StoreError::ReadOnly)
    ));
    assert!(matches!(
        reader.park_references(&references),
        Err(StoreError::ReadOnly)
    ));
    assert!(matches!(
        reader.set_metadata("k", "v", 1),
        Err(StoreError::ReadOnly)
    ));
    assert!(matches!(
        reader.delete_file_rows("a.ts"),
        Err(StoreError::ReadOnly)
    ));
    assert_eq!(reader.counts().expect("counts").pending_references, 1);
}
