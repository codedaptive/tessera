//! `nodes_table`: the `nodes` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

/// One row per symbol. `name_lower` is `name` with ASCII letters lowered, written by the store: PersistenceKit has
/// no expression index for the fork's `lower(name)`, and the fork's `lower()` folds ASCII only (ruling S-4). Flags
/// are 0 or 1; `decorators` and `type_parameters` are JSON text. `row_id` equals the row's SQLite rowid
/// (`insert_nodes` writes it, `node_row_id_migration` fills it on an older file): the node catalog projects and pages
/// by it because the EE Kit refuses to project a column the declaration does not name (S-190), and `rowid` is not
/// declared.
/// It is nullable so the migration can add it to a file that already has rows.
pub(super) fn nodes_table() -> TableDeclaration {
    let flag = |name: &str| Col::int(name).with_default(TypedValue::Int(0));
    TableDeclaration::new(
        "nodes",
        vec![
            Col::text("id"),
            Col::text("kind"),
            Col::text("name"),
            Col::text("name_lower"),
            Col::text("qualified_name"),
            Col::text("file_path"),
            Col::text("language"),
            Col::int("start_line"),
            Col::int("end_line"),
            Col::int("start_column"),
            Col::int("end_column"),
            Col::text("docstring").nullable(),
            Col::text("signature").nullable(),
            Col::text("visibility").nullable(),
            flag("is_exported"),
            flag("is_async"),
            flag("is_static"),
            flag("is_abstract"),
            Col::text("decorators").nullable(),
            Col::text("type_parameters").nullable(),
            Col::text("return_type").nullable(),
            Col::int("updated_at"),
            Col::int("row_id").nullable(),
        ],
        vec!["id".into()],
    )
}
