//! `read_layer_currency`: whether a layer root's overlay is current, read without writing.
//!
//! Proven by the tests `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current` (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;

use super::open_layer_base::open_layer_base;
use crate::registry::{project_layer_of, ProjectKind};
use ::index::overlay::{base_claim, overlay_currency_of, OverlayCurrency, OverlayError};
use ::store::location::database_path;
use ::store::{LayeredStore, StoreError};

/// `None` when `root` has no overlay layer record (`project_layer_of`, kind `Overlay`). Otherwise its base is opened
/// read-only (`open_layer_base`) and its claim checked (`base_claim`), since `overlay_currency_of` reads only the
/// layer's own commit, never the base's: a base with no settled revision (`OverlayError::BaseMoving`), or a middle
/// layer whose own base moved (`StoreError::StaleLayer`), is `Stale`. Then the overlay at `database_path(root)` is
/// opened read-only over that base and its `overlay_currency_of` answered; an overlay file not written yet
/// (`StoreError::NoIndex` from the overlay's open) is `Stale`. A base that cannot be opened, and every other store
/// error, is returned. Never writes.
pub fn read_layer_currency(state_dir: &Path, root: &Path) -> Result<Option<OverlayCurrency>, StoreError> {
    let Some(layer) = project_layer_of(state_dir, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(None);
    };
    let base = open_layer_base(state_dir, Path::new(&layer.base))?;
    match base_claim(base.as_ref()) {
        Err(OverlayError::Store(StoreError::StaleLayer { .. })) | Err(OverlayError::BaseMoving) => {
            return Ok(Some(OverlayCurrency::Stale));
        }
        Err(OverlayError::Store(error)) => return Err(error),
        // `NoRevision` and `Vcs` are not answers `base_claim` gives; a claim that is not settled is not current.
        Err(OverlayError::NoRevision | OverlayError::Vcs(_)) => return Ok(Some(OverlayCurrency::Stale)),
        Ok(_) => {}
    }
    match LayeredStore::open_reader(&database_path(root), base) {
        Ok(reader) => overlay_currency_of(&reader).map(Some),
        Err(StoreError::NoIndex { .. }) => Ok(Some(OverlayCurrency::Stale)),
        Err(error) => Err(error),
    }
}
