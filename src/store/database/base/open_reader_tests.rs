//! `Store::open_reader`: no file is no index; a file that is not a store is refused untouched; a store reads.

use crate::store::database::test_store::{reference, seeded};
use crate::store::database::{Store, StoreBatch, StoreError};
use crate::store::test_dir::TestDir;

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
