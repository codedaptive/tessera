//! `LayeredStore::shadowed_reads`: check the pin, then gather (or reuse) what the overlay hides in its base.

use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// `StoreError::StaleLayer` when the overlay is not pinned to the base's current content revision
    /// (`require_current_pin`); otherwise the `ShadowedReads` of the overlay as it is now. Every merged read starts
    /// here. The set (`unpinned_shadow`) is cached under (pin, overlay content revision): every table it reads is a
    /// content table, so an overlay write moves the key, as does a re-pin; and while the pin matches, the base has
    /// not moved either.
    pub(in crate::database) fn shadowed_reads(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        self.require_current_pin()?;
        let key = (self.base_pin()?, self.overlay.content_revision()?);
        let mut cache = self.shadow_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached, shadow)) = &*cache {
            if *cached == key {
                return Ok(Arc::clone(shadow));
            }
        }
        let shadow = Arc::new(self.unpinned_shadow()?);
        *cache = Some((key, Arc::clone(&shadow)));
        Ok(shadow)
    }
}
