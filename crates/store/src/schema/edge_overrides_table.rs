//! `edge_overrides_table`: the `edge_overrides` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

use crate::row::ABSENT_COORDINATE;

/// One row per base edge hidden in this layer. The primary key `(source, target, kind, line, col)` is the `edges`
/// table's unique key (design D3), with `line` and `col` NOT NULL and `ABSENT_COORDINATE` for no coordinate as
/// there. There is no rowid `id` column: a rowid belongs to one file, and a key across layers is never a rowid (D3).
pub(super) fn edge_overrides_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edge_overrides",
        vec![
            Col::text("source"),
            Col::text("target"),
            Col::text("kind"),
            coordinate("line"),
            coordinate("col"),
        ],
        vec![
            "source".into(),
            "target".into(),
            "kind".into(),
            "line".into(),
            "col".into(),
        ],
    )
}
