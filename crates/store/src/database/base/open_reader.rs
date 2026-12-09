//! `Store::open_reader`: open an existing index for reading only.

use std::path::Path;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Open the index at `path` for reading: `Store::open_layer_reader`'s open asking for an index, which documents
    /// the rest. An overlay at any recorded version is `StoreError::OverlayNeedsBase`: it opens only as a
    /// `LayeredStore` over its base (`LayeredStore::open` or `LayeredStore::open_reader`).
    pub fn open_reader(path: &Path) -> Result<Store, StoreError> {
        Store::open_layer_reader(path, false)
    }
}
