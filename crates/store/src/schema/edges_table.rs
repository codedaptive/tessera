//! `edges_table`: the `edges` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

use crate::store::row::ABSENT_COORDINATE;

/// One row per relationship. `id` is a nullable INTEGER primary key, which SQLite makes the rowid and fills in
/// when an insert leaves it out (PersistenceKit cannot declare AUTOINCREMENT). `line` and `col` are NOT NULL with
/// `ABSENT_COORDINATE` for no coordinate, so the unique constraint on `(source, target, kind, line, col)` is the
/// fork's `idx_edges_identity`: an edge emitted twice is stored once. That constraint's index also serves lookups
/// by `source`.
pub(super) fn edges_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edges",
        vec![
            Col::int("id").nullable(),
            Col::text("source"),
            Col::text("target"),
            Col::text("kind"),
            Col::text("metadata").nullable(),
            coordinate("line"),
            coordinate("col"),
            Col::text("provenance").nullable(),
        ],
        vec!["id".into()],
    )
    .with_unique_constraints(vec![vec![
        "source".into(),
        "target".into(),
        "kind".into(),
        "line".into(),
        "col".into(),
    ]])
}
