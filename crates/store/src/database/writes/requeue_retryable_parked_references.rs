//! `Store::requeue_retryable_parked_references`: reopen the failed references the fork would retry by name.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::database::writes::retryable_parked_ids::retryable_parked_ids;

impl Store {
    /// Requeue the fork's `getRetryableFailedReferences` selection: tail, module-parked whole name and member,
    /// plus receiver ranges. Over-ceiling keys are skipped whole; tail/member populations share a name ceiling,
    /// whole names and receivers each have independent name ceilings, and module tails use the module ceiling.
    /// Selection and status-only updates share one writer transaction. Return distinct rows changed, preserving
    /// every other field; even empty input commits one revision, and a reader is refused before any selection.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_retryable_parked_references(
                layer,
                names,
                per_name_ceiling,
                per_module_ceiling,
            );
        }
        self.write_transaction(|rows| {
            let ids: Vec<i64> =
                retryable_parked_ids(rows, names, per_name_ceiling, per_module_ceiling)?
                    .into_iter()
                    .collect();
            let values = BTreeMap::from([("status".into(), TypedValue::Text("pending".into()))]);
            let mut changed = 0;
            for chunk in ids.chunks(IN_CHUNK) {
                changed += rows
                    .update("unresolved_refs", values.clone(), &reference_ids_in(chunk))
                    .map_err(StoreError::Kit)?;
            }
            Ok(changed)
        })
    }
}
