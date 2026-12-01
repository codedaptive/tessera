//! `unresolved_refs_table`: the `unresolved_refs` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

/// One row per reference extraction could not bind. `id` is the rowid (as in `edges_table`) and is
/// `UnresolvedReference::row_id`. `status` is `pending` until a resolution pass parks the row as `failed` under
/// `name_tail`. Two columns stand in for expressions in the fork's indexes, which a Kit index predicate cannot spell:
/// `member_tail` (what follows the last dot of `reference_name`, the fork's `MEMBER_TAIL_SQL`) and `module_parked`
/// (1 when `name_tail` starts with `module:`, the fork's `GLOB 'module:*'`). The partial indexes over these rows are
/// declared in `store_indices`. `copy_ordinal` is set only on an overlay's copy of a base row (`copy_base_references`):
/// the base row's index among the base's rows of its reference key, in `references_from` order, so the copy answers
/// in that row's place (`in_place_pairs`). It is an ordinal, never a base row id, and it goes with its row.
pub(super) fn unresolved_refs_table() -> TableDeclaration {
    let text_default =
        |name: &str, value: &str| Col::text(name).with_default(TypedValue::Text(value.into()));
    TableDeclaration::new(
        "unresolved_refs",
        vec![
            Col::int("id").nullable(),
            Col::text("from_node_id"),
            Col::text("reference_name"),
            Col::text("reference_kind"),
            Col::int("line"),
            Col::int("col"),
            Col::text("candidates").nullable(),
            text_default("file_path", ""),
            text_default("language", "unknown"),
            text_default("status", "pending"),
            text_default("name_tail", ""),
            Col::text("member_tail"),
            Col::int("module_parked").with_default(TypedValue::Int(0)),
            Col::int("copy_ordinal").nullable(),
        ],
        vec!["id".into()],
    )
}
