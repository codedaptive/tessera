//! `LayeredStore::read_one_state`: run a read wholly within one state of the stack.

use super::layer_stamps::LayerStamps;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::read_settled::read_settled;
use crate::database::index_state::StateRead;

impl LayeredStore {
    /// Run `read` on the stack so every row it uses comes from one state of every layer (server spec rule 54), as
    /// `Store::read_one_state`: a commit to the overlay or to any layer below it while `read` runs sends it round
    /// again. The states are one per layer, the overlay first, then its base's. It writes nothing, so it works on an
    /// overlay opened read-only.
    pub fn read_one_state<T>(
        &self,
        mut read: impl FnMut(&LayeredStore) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        read_settled(|| self.layer_stamps(), || read(self))
    }
}
