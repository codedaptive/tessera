//! `Store::persist_resolve_batch`: write a resolve batch's edges, delete its resolved references and park its failed
//! ones, in one transaction.

use ::shared::{Edge, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;
use crate::database::writes::park_reference_rows::park_reference_rows;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;

impl Store {
    /// In one transaction, in this order: write `edges` (as `write_batch` with edges only), delete the
    /// `unresolved_refs` rows whose row id is in `resolved_row_ids` (as `delete_references_by_row_id`), and mark
    /// `failed` failed by row id (as `park_references`). These are the three calls resolve makes per batch, fused:
    /// the revision moves once instead of three times, and a failure in any step rolls back all three.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view in one overlay transaction, writing neither the base nor a base
    /// row id into the overlay (`LayeredStore::layered_persist_resolve_batch`).
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_persist_resolve_batch(edges, resolved_row_ids, failed);
        }
        self.write_transaction(|rows| {
            let written = write_rows(rows, &StoreBatch { edges, ..StoreBatch::default() })?;
            let deleted = delete_reference_rows(rows, resolved_row_ids)?;
            let parked = park_reference_rows(rows, failed)?;
            Ok(ResolveBatchReport { written, deleted, parked })
        })
    }
}
