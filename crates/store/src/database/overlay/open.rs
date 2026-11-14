//! `LayeredStore::open`: open an existing overlay over its base.

use std::path::Path;
use std::time::Duration;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// Open the overlay file at `overlay_path` as its writer, over `base`, keeping its rows and its pin as they are.
    /// A path that is not a file is `StoreError::NoIndex` and nothing is created; a file not marked
    /// `LAYER_KIND_OVERLAY` is `StoreError::NotAnOverlay`, refused before anything is written to it. Otherwise this is
    /// `Store::open_writer` (version checks, migrations, the 30 s busy timeout). Whether the pin still matches
    /// `base` is not checked here: each read checks it.
    pub fn open(
        overlay_path: &Path,
        base: Box<dyn OverlayBase>,
    ) -> Result<LayeredStore, StoreError> {
        if !overlay_path.is_file() {
            return Err(StoreError::NoIndex {
                path: overlay_path.to_path_buf(),
            });
        }
        let overlay = Store::open_layer_writer(
            overlay_path,
            Duration::from_secs_f64(WRITER_BUSY_TIMEOUT_SECS),
            true,
        )?;
        Ok(LayeredStore {
            overlay,
            depth: base.layer_depth() + 1,
            base,
            shadow_cache: std::sync::Mutex::new(None),
        })
    }
}
