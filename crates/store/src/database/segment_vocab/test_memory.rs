//! Test-only: the Kit's in-memory rows, a stand-in for SQLite so the segment-vocabulary helpers run as unit tests.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration as Col, EstateConfiguration, RowKey, RowStore, SchemaDeclaration, Storage,
    StorageRow, TableDeclaration, TypedValue,
};

/// In-memory rows holding a `nodes` table of `(id, kind, name)` and a `name_segment_vocab` table keyed by
/// `(segment, name)`. Keep the storage alive as long as the rows. The in-memory backend does not refuse a second
/// row with the same composite key, so a test of `INSERT OR IGNORE` needs a real store.
pub(super) fn memory_rows() -> (InMemoryStorage, Arc<dyn RowStore>) {
    let kit = InMemoryStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::InMemory));
    let nodes = TableDeclaration::new(
        "nodes",
        vec![Col::text("id"), Col::text("kind"), Col::text("name")],
        vec!["id".into()],
    );
    let vocab = TableDeclaration::new(
        "name_segment_vocab",
        vec![Col::text("segment"), Col::text("name")],
        vec!["segment".into(), "name".into()],
    );
    kit.open(&SchemaDeclaration::new("segment-vocab-test", 1, vec![nodes, vocab])).unwrap();
    let rows = kit.row_store();
    (kit, rows)
}

/// Store a node row `id` of `kind` named `name`.
pub(super) fn put_node(rows: &dyn RowStore, id: &str, kind: &str, name: &str) {
    let text = |value: &str| TypedValue::Text(value.into());
    let values = BTreeMap::from([
        ("id".to_string(), text(id)),
        ("kind".to_string(), text(kind)),
        ("name".to_string(), text(name)),
    ]);
    rows.insert("nodes", values).unwrap();
}

/// The text in `column` of `row`.
pub(super) fn text(row: &StorageRow, column: &str) -> String {
    match row.get(column) {
        Some(TypedValue::Text(value)) => value.clone(),
        other => panic!("{column}: {other:?}"),
    }
}
