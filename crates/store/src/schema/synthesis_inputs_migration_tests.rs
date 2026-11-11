use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage};
use rusqlite::Connection;

use super::{store_schema, STORE_KIT_ID};
use crate::database::Store;
use crate::test_dir::TestDir;

fn v1_file(label: &str, populated: bool) -> TestDir {
    let dir = TestDir::new(label);
    let path = dir.join("index.db");
    let kit = SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 },
    )).unwrap();
    let tables = store_schema().tables.into_iter().filter(|table| table.name != "synthesis_inputs").collect();
    kit.open(&SchemaDeclaration::new(STORE_KIT_ID, 1, tables)).unwrap();
    drop(kit);
    if populated {
        let raw = Connection::open(&path).unwrap();
        raw.execute("INSERT INTO files (path, content_hash, language, size, modified_at, indexed_at, node_count, generated) VALUES ('a.ts', 'hash', 'typescript', 10, 1, 2, 1, 0)", []).unwrap();
    }
    dir
}

#[test]
fn synthesis_inputs_fresh_schema_has_cascading_file_key_and_no_pending_flag() {
    let dir = TestDir::new("synthesis-schema-fresh");
    let path = dir.join("index.db");
    let store = Store::open_writer(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 2);
    assert_eq!(store.metadata("synthesis_pending").unwrap(), None);
    let raw = Connection::open(&path).unwrap();
    let mut columns = raw.prepare("PRAGMA table_info(synthesis_inputs)").unwrap();
    let columns = columns.query_map([], |row| Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(5)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(columns, [("file_path".to_string(), "TEXT".to_string(), 1)]);
    let mut keys = raw.prepare("PRAGMA foreign_key_list(synthesis_inputs)").unwrap();
    let keys = keys.query_map([], |row| Ok((row.get::<_, String>(2)?, row.get::<_, String>(3)?, row.get::<_, String>(4)?, row.get::<_, String>(6)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(keys, [("files".to_string(), "file_path".to_string(), "path".to_string(), "CASCADE".to_string())]);
}

#[test]
fn synthesis_inputs_upgrade_of_populated_v1_sets_pending() {
    let dir = v1_file("synthesis-schema-populated", true);
    let path = dir.join("index.db");
    let store = Store::open_writer(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 2);
    assert_eq!(store.metadata("synthesis_pending").unwrap().as_deref(), Some("1"));
    let raw = Connection::open(&path).unwrap();
    let count: i64 = raw.query_row("SELECT count(*) FROM synthesis_inputs", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn synthesis_inputs_upgrade_of_empty_v1_does_not_set_pending() {
    let dir = v1_file("synthesis-schema-empty", false);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    assert_eq!(store.schema_version().unwrap(), 2);
    assert_eq!(store.metadata("synthesis_pending").unwrap(), None);
}
