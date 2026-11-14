//! `LayeredStore::copy_parked_base_references`: bring the base's parked references a requeue may reopen into the
//! overlay.

use std::collections::HashSet;

use ::shared::UnresolvedReference;

use super::copy_base_references::copy_base_references;
use super::layered_store::LayeredStore;
use super::parked_base_references::parked_base_references;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

impl LayeredStore {
    /// Copy into the overlay, in one overlay transaction, every visible base row of each key a visible parked base
    /// reference `wanted` accepts has (`copy_base_references`): parked rows stay parked and a pending duplicate of
    /// the key stays pending, so the merged view's rows are unchanged, only now held by the overlay. A requeue then
    /// runs as the overlay's own write and sees every parked row of the merged view it may reopen. `wanted` may
    /// accept more than the requeue reopens. Copies are written in base row id order. Nothing to copy writes nothing.
    pub(in crate::database) fn copy_parked_base_references(
        &self,
        wanted: impl Fn(&UnresolvedReference) -> bool,
    ) -> Result<(), StoreError> {
        let shadow = self.write_shadow()?;
        let parked: Vec<UnresolvedReference> =
            parked_base_references(&*self.base, &shadow)?.into_iter().filter(|reference| wanted(reference)).collect();
        let parked_ids: HashSet<i64> = parked.iter().filter_map(|reference| reference.row_id).collect();
        let keys: HashSet<ReferenceKey> = parked.iter().map(ReferenceKey::from).collect();
        let mut copies = Vec::new();
        for key in &keys {
            copies.extend(visible_base_references(&*self.base, &shadow, key)?);
        }
        if copies.is_empty() {
            return Ok(());
        }
        copies.sort_by_key(|reference| reference.row_id);
        self.overlay.write_transaction(|rows| {
            copy_base_references(rows, &copies, |reference| reference.row_id.is_some_and(|id| parked_ids.contains(&id)))
        })?;
        Ok(())
    }
}
