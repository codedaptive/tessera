//! `max_node_row_id`: the highest stored `row_id`, or 0, read from the Kit's in-memory rows.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration as Col, EstateConfiguration, RowKey, RowStore, SchemaDeclaration, Storage,
    TableDeclaration, TypedValue,
};

use super::max_node_row_id::max_node_row_id;

/// In-memory rows holding a `nodes` table of `(id, row_id)`. Keep the storage alive as long as the rows.
fn memory_nodes() -> (InMemoryStorage, Arc<dyn RowStore>) {
    let kit = InMemoryStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::InMemory));
    let nodes = TableDeclaration::new("nodes", vec![Col::text("id"), Col::int("row_id").nullable()], vec!["id".into()]);
    kit.open(&SchemaDeclaration::new("max-node-row-id-test", 1, vec![nodes])).unwrap();
    let rows = kit.row_store();
    (kit, rows)
}

fn put(rows: &dyn RowStore, id: &str, row_id: TypedValue) {
    let values = BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())), ("row_id".to_string(), row_id)]);
    rows.insert("nodes", values).unwrap();
}

#[test]
fn zut_an_empty_table_gives_zero() {
    let (_kit, rows) = memory_nodes();
    assert_eq!(max_node_row_id(rows.as_ref()).unwrap(), 0);
}

#[test]
fn zut_rows_give_the_highest_row_id() {
    let (_kit, rows) = memory_nodes();
    put(rows.as_ref(), "a", TypedValue::Int(4));
    put(rows.as_ref(), "b", TypedValue::Int(9));
    put(rows.as_ref(), "c", TypedValue::Int(2));
    assert_eq!(max_node_row_id(rows.as_ref()).unwrap(), 9);
}

#[test]
fn zut_a_top_row_without_a_row_id_gives_zero() {
    let (_kit, rows) = memory_nodes();
    put(rows.as_ref(), "a", TypedValue::Null);
    assert_eq!(max_node_row_id(rows.as_ref()).unwrap(), 0);
}
