//! `Store::copied_in`: whether this store's own copied-in mark is set.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::schema::COPIED_IN_KEY;

impl Store {
    /// Whether this store's own copied-in mark (`COPIED_IN_KEY`, server spec rule 55) is set, never the stack's. On an
    /// overlay write handle (`LayeredStore::into_store`) it is the overlay's own mark (`LayeredStore::copied_in`), once
    /// the pin is checked. To read it in one state with the revision, call it inside `Store::read_one_state` (rule
    /// 54).
    pub fn copied_in(&self) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.copied_in();
        }
        Ok(self.metadata(COPIED_IN_KEY)?.is_some())
    }
}
