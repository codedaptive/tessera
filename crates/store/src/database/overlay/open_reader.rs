//! `LayeredStore::open_reader`: open an existing overlay over its base, for reading only.

use std::path::Path;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// Open the overlay file at `overlay_path` read-only over `base`, as `Store::open_reader` opens an index: no Kit
    /// `open`, so no DDL and no migration; no WAL heal; the reader busy timeout. It refuses:
    /// - a path that is not a file: `StoreError::NoIndex`, and nothing is created;
    /// - a file recording a version but not marked `LAYER_KIND_OVERLAY`: `StoreError::NotAnOverlay`, at any version;
    /// - then a recorded version other than `STORE_SCHEMA_VERSION`: `StoreError::SchemaVersion` (a reader does not
    ///   migrate an older overlay; its writer, `LayeredStore::open`, does);
    /// - contention past the reader busy timeout: a retryable `StoreError::Kit`.
    ///
    /// The overlay is opened with `writable` false, and every layered write reaches `require_writer` before it reads
    /// the base (`write_shadow`) or writes, so every write through it is `StoreError::ReadOnly`. Whether the pin still
    /// matches `base` is not checked here: each read checks it (`StoreError::StaleLayer`).
    pub fn open_reader(
        overlay_path: &Path,
        base: Box<dyn OverlayBase>,
    ) -> Result<LayeredStore, StoreError> {
        let overlay = Store::open_layer_reader(overlay_path, true)?;
        Ok(LayeredStore::new(overlay, base))
    }
}
