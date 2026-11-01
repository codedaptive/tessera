//! `reference_kinds_in`: a reference-kind filter on `unresolved_refs`.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::ReferenceKind;

/// `unresolved_refs.reference_kind IN (kinds)`, or `None` for no kinds. Unlike `kinds_in` for edges, no kinds means
/// no rows, not every kind (the fork's reference readers return nothing for an empty `kinds`): callers return empty
/// on `None`.
pub(in crate::store::database) fn reference_kinds_in(
    kinds: &[ReferenceKind],
) -> Option<StoragePredicate> {
    if kinds.is_empty() {
        return None;
    }
    let values = kinds
        .iter()
        .map(|k| TypedValue::Text(k.as_str().to_string()))
        .collect();
    Some(StoragePredicate::In(
        Column::new("unresolved_refs", "reference_kind"),
        values,
    ))
}
