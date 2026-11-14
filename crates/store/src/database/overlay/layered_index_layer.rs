//! `IndexLayer for LayeredStore`: an overlay's identity and change stamps.

use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use crate::database::base::store_error::StoreError;
use crate::database::layered::{IndexLayer, LayerId};

/// The layer is the overlay's own file. Every stamp first checks the pin (`LayeredStore::require_current_pin`) and
/// answers nothing on a stale or unpinned overlay. `revision` and `content_revision` are the overlay store's own
/// counters: a write to the overlay moves them, a write to the base does not (it makes the overlay stale instead).
/// `last_indexed_at` is the greatest `indexed_at` over the files the stack answers with: the overlay's files and the
/// base's files at paths the overlay neither holds nor tombstones.
impl IndexLayer for LayeredStore {
    fn layer_id(&self) -> LayerId {
        LayerId::new(self.overlay.path())
    }

    fn revision(&self) -> Result<u64, StoreError> {
        self.require_current_pin()?;
        self.overlay.revision()
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        self.require_current_pin()?;
        self.overlay.content_revision()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        self.require_current_pin()?;
        let overlay_files = self.overlay.all_files()?;
        let shadowed = shadowed_paths(&self.overlay)?;
        let base_latest = self
            .base
            .all_files()?
            .into_iter()
            .filter(|file| !shadowed.contains(&file.path))
            .map(|file| file.indexed_at)
            .max();
        let overlay_latest = overlay_files.iter().map(|file| file.indexed_at).max();
        Ok(base_latest.max(overlay_latest))
    }
}
