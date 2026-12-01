//! `Store::park_references`: mark references failed, under the tail a later sync retries them by.

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::park_reference_rows::park_reference_rows;

impl Store {
    /// Mark each of `references` failed by its `row_id`, one transaction for all (the fork's
    /// `markReferencesFailedByRowIds`): `status` becomes `failed`, `name_tail` the reference's
    /// `reference_name_tail`, and `module_parked` 1 when that tail starts with `module:`. By row id, never by name,
    /// so a sibling reference with the same name in a later batch is not parked before it is tried (fork #1269). A
    /// reference without a `row_id` is skipped. Returns the number of rows changed.
    /// On an overlay write handle (`LayeredStore::into_store`) the row ids are the layered ids the handle's reads
    /// hand out, and it does the same to the merged view in one overlay transaction, writing neither the base nor a
    /// base row id into the overlay (`LayeredStore::layered_park_references`).
    pub fn park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_park_references(references);
        }
        self.write_transaction(|rows| park_reference_rows(rows, references))
    }
}
