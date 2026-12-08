//! `LayerStamps for Store`: a store's stamps, from its own rows or its stack's.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::layer_state::LayerState;
use crate::database::layered::LayerId;
use crate::database::overlay::layer_stamps::LayerStamps;
use crate::database::search::read_revision::read_revision;
use crate::schema::{COPIED_IN_KEY, INDEXED_AT_COMMIT_KEY};

/// On an overlay write handle (`LayeredStore::into_store`), the stack's stamps (`LayerStamps for LayeredStore`).
/// Otherwise one entry from this store's own rows: its revision counter (0 before any commit), its state and its
/// copied-in mark.
impl LayerStamps for Store {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layer_stamps();
        }
        let state = LayerState {
            layer: LayerId::new(self.path()),
            recorded_revision: self.metadata(INDEXED_AT_COMMIT_KEY)?,
            writes: self.write_count()?,
            completion: self.completion()?,
        };
        Ok(vec![(
            read_revision(self.rows().as_ref())?.unwrap_or(0),
            state,
            self.metadata(COPIED_IN_KEY)?.is_some(),
        )])
    }
}
