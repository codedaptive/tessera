//! `project_metadata_table`: the `project_metadata` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// Key-value facts about the index (the fork's `project_metadata`), with the time each was last set.
pub(super) fn project_metadata_table() -> TableDeclaration {
    TableDeclaration::new(
        "project_metadata",
        vec![Col::text("key"), Col::text("value"), Col::int("updated_at")],
        vec!["key".into()],
    )
}
