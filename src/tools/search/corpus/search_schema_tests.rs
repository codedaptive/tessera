use persistence_kit::{ColumnType, Storage};

use super::search_kit_id::SEARCH_KIT_ID;
use super::search_schema::search_schema;
use super::search_schema_version::SEARCH_SCHEMA_VERSION;
use super::sidecar_storage::sidecar_storage;
use crate::shared::test_support::TempDir;

#[test]
fn every_column_is_int_or_text_so_a_reader_needs_no_open() {
    let schema = search_schema();
    for table in &schema.tables {
        for column in &table.columns {
            assert!(
                matches!(column.column_type, ColumnType::Int | ColumnType::Text),
                "{}.{}",
                table.name,
                column.name
            );
        }
    }
}

#[test]
fn opening_records_the_version_under_the_sidecar_kit_id() {
    let dir = TempDir::new("search-schema");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    assert_eq!(
        storage.current_schema_version_for(SEARCH_KIT_ID).unwrap(),
        SEARCH_SCHEMA_VERSION
    );
}
