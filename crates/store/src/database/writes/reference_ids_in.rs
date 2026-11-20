//! `reference_ids_in`: the predicate that picks `unresolved_refs` rows by row id.

use persistence_kit::{Column, StoragePredicate, TypedValue};

/// `unresolved_refs.id IN (ids)`, each id bound as an integer in the order given, repeats kept.
/// `delete_reference_rows` and `park_reference_rows` use it for each chunk of row ids.
pub(in crate::database) fn reference_ids_in(ids: &[i64]) -> StoragePredicate {
    let values = ids.iter().map(|id| TypedValue::Int(*id)).collect();
    StoragePredicate::In(Column::new("unresolved_refs", "id"), values)
}
