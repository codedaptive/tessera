//! `LayeredStore::create`: make a new, empty overlay over a base.

use std::path::Path;

use super::layered_store::LayeredStore;
use super::now_millis::now_millis;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::clear_search_counts_pending::clear_search_counts_pending;
use crate::schema::{BASE_CONTENT_REVISION_KEY, LAYER_KIND_KEY, LAYER_KIND_OVERLAY};

impl LayeredStore {
    /// Create an overlay file at `overlay_path` over `base`: a new store file (and its folder when missing), marked
    /// `LAYER_KIND_OVERLAY` and pinned to `base`'s current content revision, so the new, empty overlay is current.
    /// A path where anything already exists is `StoreError::LayerExists` and is left as it is: an existing index is
    /// never turned into an overlay, and an existing overlay is rebuilt with `LayeredStore::clear_overlay` instead.
    /// The base's revision is read before the file is made, so a failing base creates nothing. The kind is written
    /// before the pin: a create that stops between them leaves an unpinned overlay, which reads as stale. The new
    /// file's BM25 counts start built (`clear_search_counts_pending` on the pending flag the writer open sets on a new
    /// file): it holds no nodes, so its counts are complete, and every later batch writes its own.
    pub fn create(
        overlay_path: &Path,
        base: Box<dyn OverlayBase>,
    ) -> Result<LayeredStore, StoreError> {
        if overlay_path.exists() {
            return Err(StoreError::LayerExists {
                path: overlay_path.to_path_buf(),
            });
        }
        let pin = base.content_revision()?;
        let overlay = Store::open_writer(overlay_path)?;
        clear_search_counts_pending(overlay.rows().as_ref())?;
        let now = now_millis();
        overlay.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, now)?;
        overlay.set_metadata(BASE_CONTENT_REVISION_KEY, &pin.to_string(), now)?;
        Ok(LayeredStore {
            overlay,
            depth: base.layer_depth() + 1,
            base,
            shadow_cache: std::sync::Mutex::new(None),
        })
    }
}
