//! Repairable means empty or proven SQLite without a nodes table, never a foreign file.

use super::{database_path, has_schemaless_db};
use crate::test_dir::TestDir;
use crate::Store;
use rusqlite::Connection;

#[test]
fn classifies_missing_empty_tableless_schema_and_foreign_without_mutation() {
    let root = TestDir::new("schemaless-classify");
    let path = database_path(root.path());
    assert!(!has_schemaless_db(root.path()));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"").unwrap();
    assert!(has_schemaless_db(root.path()));
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
    for foreign in [b"hello".to_vec(), vec![b'x'; 4096]] {
        std::fs::write(&path, &foreign).unwrap();
        assert!(!has_schemaless_db(root.path()));
        assert_eq!(std::fs::read(&path).unwrap(), foreign);
    }
    std::fs::remove_file(&path).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    assert!(has_schemaless_db(root.path()));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!path.with_extension("db-wal").exists());
    let store = Store::open_writer(&path).unwrap();
    assert!(!has_schemaless_db(root.path()));
    drop(store);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(!has_schemaless_db(root.path()));
}
