//! `reference_ids_in`: the predicate that picks `unresolved_refs` rows by row id.

use persistence_kit::{Column, StoragePredicate, TypedValue};

/// `unresolved_refs.id IN (ids)`, each id bound as an integer in the order given, repeats kept.
/// `delete_reference_rows`, `park_reference_rows`, `Store::requeue_parked_references_by_language` and
/// `Store::requeue_retryable_parked_references` use it for each chunk of row ids.
pub(in crate::database) fn reference_ids_in(ids: &[i64]) -> StoragePredicate {
    let values = ids.iter().map(|id| TypedValue::Int(*id)).collect();
    StoragePredicate::In(Column::new("unresolved_refs", "id"), values)
}
