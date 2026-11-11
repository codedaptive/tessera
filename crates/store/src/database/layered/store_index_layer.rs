//! `IndexLayer for Store`: a single layer's identity and change stamps.

use super::index_layer::IndexLayer;
use super::layer_id::LayerId;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// The layer is the store's database file; each stamp calls the inherent method of the same name.
impl IndexLayer for Store {
    fn layer_id(&self) -> LayerId {
        LayerId::new(Store::path(self))
    }

    fn revision(&self) -> Result<u64, StoreError> {
        Store::revision(self)
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        Store::content_revision(self)
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        Store::last_indexed_at(self)
    }
}
