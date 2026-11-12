//! `store_schema`: every column is Int or Text, and every index names columns its table has.

use persistence_kit::ColumnType;

use super::{store_schema, STORE_KIT_ID, STORE_SCHEMA_VERSION};

#[test]
fn bm25_schema_declares_seven_tables() {
    let schema = store_schema();
    assert_eq!(schema.kit_id, STORE_KIT_ID);
    assert_eq!(schema.version, STORE_SCHEMA_VERSION);
    let names: Vec<&str> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "nodes",
            "edges",
            "files",
            "unresolved_refs",
            "project_metadata",
            "search_lengths",
            "search_terms"
        ]
    );
}

#[test]
fn every_column_is_int_or_text_so_a_reader_needs_no_schema() {
    for table in store_schema().tables {
        for column in &table.columns {
            assert!(
                matches!(column.column_type, ColumnType::Int | ColumnType::Text),
                "{}.{}",
                table.name,
                column.name
            );
        }
        assert!(table.generated_columns.is_empty(), "{}", table.name);
    }
}

#[test]
fn every_index_and_key_names_columns_of_its_table() {
    let schema = store_schema();
    for index in &schema.indices {
        let table = schema
            .tables
            .iter()
            .find(|t| t.name == index.table)
            .expect("table");
        for column in &index.columns {
            assert!(
                table.columns.iter().any(|c| &c.name == column),
                "{} {column}",
                index.name
            );
        }
    }
    for table in &schema.tables {
        let keys = table
            .primary_key
            .iter()
            .chain(table.unique_constraints.iter().flatten());
        for column in keys {
            assert!(
                table.columns.iter().any(|c| &c.name == column),
                "{} {column}",
                table.name
            );
        }
    }
}
