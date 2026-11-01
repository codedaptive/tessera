//! `Store::requeue_retryable_parked_references`: reopen the failed references the fork would retry by name.

use std::collections::BTreeMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::text_in_chunks::IN_CHUNK;
use crate::store::database::writes::retryable_parked_ids::retryable_parked_ids;

impl Store {
    /// Requeue the fork's `getRetryableFailedReferences` selection: tail, module-parked whole name and member,
    /// plus receiver ranges. Over-ceiling keys are skipped whole; tail/member populations share a name ceiling,
    /// whole names and receivers each have independent name ceilings, and module tails use the module ceiling.
    /// Selection and status-only updates share one writer transaction. Return distinct rows changed, preserving
    /// every other field; even empty input commits one revision, and a reader is refused before any selection.
    pub fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        self.write_transaction(|rows| {
            let ids: Vec<_> =
                retryable_parked_ids(rows, names, per_name_ceiling, per_module_ceiling)?
                    .into_iter()
                    .map(TypedValue::Int)
                    .collect();
            let values = BTreeMap::from([("status".into(), TypedValue::Text("pending".into()))]);
            let mut changed = 0;
            for chunk in ids.chunks(IN_CHUNK) {
                let predicate =
                    StoragePredicate::In(Column::new("unresolved_refs", "id"), chunk.to_vec());
                changed += rows
                    .update("unresolved_refs", values.clone(), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(changed)
        })
    }
}
