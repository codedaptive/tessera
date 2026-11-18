//! `node_row_id_migration`: the step to version 7, which gives `nodes` a declared row id equal to SQLite's rowid.

use persistence_kit::{ColumnDeclaration as Col, IndexDeclaration, Migration, SchemaOperation};

/// Version 5 to 7 (version 6 is reserved for the search-terms-bulk work; the Kit replays a hop that skips a
/// version): adds the nullable `nodes.row_id`, fills it with each row's SQLite rowid, and indexes it unique. The EE
/// Kit refuses to project a column the table declaration does not name (S-190), so the catalog reads `row_id`,
/// never `rowid`; `insert_nodes` keeps it equal to the rowid on every later write. The index is made here, not in `store_indices`,
/// because the Kit creates declared indices before it replays migrations, when a version 5 file has no `row_id`
/// yet. The column add finds the column present on a file the declared table created, and the fill touches only
/// rows still NULL.
pub(super) fn node_row_id_migration() -> Migration {
    Migration {
        from_version: 5,
        to_version: 7,
        operations: vec![
            SchemaOperation::AddColumn {
                table: "nodes".into(),
                column: Col::int("row_id").nullable(),
            },
            SchemaOperation::Custom {
                sqlite: Some("UPDATE nodes SET row_id = rowid WHERE row_id IS NULL;".into()),
                postgresql: None,
            },
            SchemaOperation::AddIndex(
                IndexDeclaration::new("idx_nodes_row_id", "nodes", vec!["row_id".into()]).unique(),
            ),
        ],
    }
}
