//! `Store::requeue_parked_references`: put parked (failed) references back to pending, all or by tail.

use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::query::text_in_chunks::text_in_chunks;

impl Store {
    /// Set `status` back to `pending` on parked references, in one transaction, for the next resolution pass to try
    /// again (the fork's re-open of failed references: `UPDATE unresolved_refs SET status = 'pending' WHERE status =
    /// 'failed' ...`). `None` re-opens every parked reference; `Some(names)` only those parked under one of `names`:
    /// the `name_tail` `park_references` wrote (`reference_name_tail`: a call's last segment, `module:<name>` for one
    /// waiting on a module), one `UPDATE` per `IN_CHUNK` names. `name_tail` and `module_parked` are left as they
    /// are, as the fork leaves its tail, and only ever read together with `status = 'failed'`. Returns the rows
    /// re-opened; a pending reference is never counted.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_parked_references(layer, names);
        }
        self.write_transaction(|rows| {
            let Some(names) = names else {
                return requeue(rows, failed());
            };
            let mut changed = 0;
            for tails in text_in_chunks("unresolved_refs", "name_tail", names) {
                changed += requeue(rows, StoragePredicate::And(vec![failed(), tails]))?;
            }
            Ok(changed)
        })
    }
}

/// `unresolved_refs.status = 'failed'`.
fn failed() -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("unresolved_refs", "status"),
        TypedValue::Text("failed".into()),
    )
}

/// Set `status` to `pending` on the rows matching `predicate`; the rows changed.
fn requeue(rows: &dyn RowStore, predicate: StoragePredicate) -> Result<usize, StoreError> {
    let values = BTreeMap::from([("status".to_string(), TypedValue::Text("pending".into()))]);
    rows.update("unresolved_refs", values, &predicate)
        .map_err(StoreError::Kit)
}
