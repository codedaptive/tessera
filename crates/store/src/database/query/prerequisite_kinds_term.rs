//! `prerequisite_kinds_term`: the optional prerequisite-kind predicate on pending references.

use persistence_kit::{Column, StoragePredicate, TypedValue};

/// The reference kinds resolution settles before the others (the fork's `getUnresolvedReferencesBatchAfter`, #1577).
const PREREQUISITE_KINDS: [&str; 3] = ["imports", "extends", "implements"];

/// `None` for every kind (no term); `Some(true)` for `unresolved_refs.reference_kind IN (imports, extends,
/// implements)`; `Some(false)` for every other kind (`NOT IN` the same list).
pub(in crate::database) fn prerequisite_kinds_term(
    prerequisites: Option<bool>,
) -> Option<StoragePredicate> {
    let wanted = prerequisites?;
    let kinds = PREREQUISITE_KINDS
        .iter()
        .map(|k| TypedValue::Text(k.to_string()))
        .collect();
    let kind_in = StoragePredicate::In(Column::new("unresolved_refs", "reference_kind"), kinds);
    Some(if wanted {
        kind_in
    } else {
        StoragePredicate::Not(Box::new(kind_in))
    })
}
