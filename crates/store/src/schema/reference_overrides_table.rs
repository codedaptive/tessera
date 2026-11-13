//! `reference_overrides_table`: the `reference_overrides` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// One row per base reference hidden in this layer; the overriding row lives in the overlay's `unresolved_refs`.
/// The primary key `(from_node_id, reference_name, reference_kind, line, col)` is the overlay's reference key
/// (ruling S-120 (1)). `unresolved_refs` has no unique constraint, so base rows identical on this key are hidden and
/// overridden together, by one override row.
pub(super) fn reference_overrides_table() -> TableDeclaration {
    TableDeclaration::new(
        "reference_overrides",
        vec![
            Col::text("from_node_id"),
            Col::text("reference_name"),
            Col::text("reference_kind"),
            Col::int("line"),
            Col::int("col"),
        ],
        vec![
            "from_node_id".into(),
            "reference_name".into(),
            "reference_kind".into(),
            "line".into(),
            "col".into(),
        ],
    )
}
