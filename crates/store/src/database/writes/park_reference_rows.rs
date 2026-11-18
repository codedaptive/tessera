//! `park_reference_rows`: inside a write transaction, mark references failed by row id.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use ::shared::UnresolvedReference;
use crate::database::base::store_error::StoreError;
use crate::database::writes::parked_values::parked_values;

/// Mark each of `references` failed by its `row_id` on `rows` (the caller's transaction): `status` becomes
/// `failed`, `name_tail` the reference's `reference_name_tail`, and `module_parked` 1 when that tail starts with
/// `module:`. A reference without a `row_id` is skipped. Returns the number of rows changed.
/// `Store::park_references` and `Store::persist_resolve_batch` run it.
pub(in crate::database) fn park_reference_rows(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
) -> Result<usize, StoreError> {
    let mut changed = 0;
    for reference in references {
        let Some(row_id) = reference.row_id else {
            continue;
        };
        let values = parked_values(&reference.reference_name, reference.reference_kind);
        let by_id = StoragePredicate::Eq(
            Column::new("unresolved_refs", "id"),
            TypedValue::Int(row_id),
        );
        changed += rows
            .update("unresolved_refs", values, &by_id)
            .map_err(StoreError::Kit)?;
    }
    Ok(changed)
}
