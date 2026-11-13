//! `path_tombstones_table`: the `path_tombstones` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// One row per path deleted in this layer: it hides the base's rows for that path. `path` is the primary key, so a
/// path is tombstoned at most once.
pub(super) fn path_tombstones_table() -> TableDeclaration {
    TableDeclaration::new("path_tombstones", vec![Col::text("path")], vec!["path".into()])
}
