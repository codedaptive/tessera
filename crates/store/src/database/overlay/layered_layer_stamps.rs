//! `LayerStamps for LayeredStore`: an overlay's stamps, then its base's.

use super::layer_stamps::LayerStamps;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerState;

/// The overlay store's own entry first, then the base's entries (the base may itself be an overlay over a deeper
/// stack). No pin check: the stamps are raw, so a base that moved shows as a moved stamp.
impl LayerStamps for LayeredStore {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError> {
        let mut stamps = self.overlay.layer_stamps()?;
        stamps.extend(self.base.layer_stamps()?);
        Ok(stamps)
    }
}
