//! `Store::park_references`: mark references failed, under the tail a later sync retries them by.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::parked_values::parked_values;

impl Store {
    /// Mark each of `references` failed by its `row_id`, one transaction for all (the fork's
    /// `markReferencesFailedByRowIds`): `status` becomes `failed`, `name_tail` the reference's
    /// `reference_name_tail`, and `module_parked` 1 when that tail starts with `module:`. By row id, never by name,
    /// so a sibling reference with the same name in a later batch is not parked before it is tried (fork #1269). A
    /// reference without a `row_id` is skipped. Returns the number of rows changed.
    pub fn park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        self.write_transaction(|rows| {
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
        })
    }
}
