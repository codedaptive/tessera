//! `Store::park_references`: mark references failed, under the tail a later sync retries them by.

use std::collections::BTreeMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::in_transaction::in_transaction;
use super::store::Store;
use super::store_error::StoreError;
use crate::shared::UnresolvedReference;
use crate::store::reference_tail::reference_name_tail;

impl Store {
    /// Mark each of `references` failed by its `row_id`, one transaction for all (the fork's
    /// `markReferencesFailedByRowIds`): `status` becomes `failed`, `name_tail` the reference's
    /// `reference_name_tail`, and `module_parked` 1 when that tail starts with `module:`. By row id, never by name,
    /// so a sibling reference with the same name in a later batch is not parked before it is tried (fork #1269). A
    /// reference without a `row_id` is skipped. Returns the number of rows changed.
    pub fn park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        self.require_writer()?;
        let rows = self.rows.as_ref();
        in_transaction(rows, || {
            let mut changed = 0;
            for reference in references {
                let Some(row_id) = reference.row_id else {
                    continue;
                };
                let kind = reference.reference_kind.as_str();
                let tail = reference_name_tail(&reference.reference_name, Some(kind));
                let parked = i64::from(tail.starts_with("module:"));
                let values = BTreeMap::from([
                    ("status".to_string(), TypedValue::Text("failed".into())),
                    ("name_tail".to_string(), TypedValue::Text(tail)),
                    ("module_parked".to_string(), TypedValue::Int(parked)),
                ]);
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
