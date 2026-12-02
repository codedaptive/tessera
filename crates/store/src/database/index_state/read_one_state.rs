//! `Store::read_one_state`: run a read wholly within one state of the index.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::read_settled::read_settled;
use crate::database::index_state::state_read::StateRead;
use crate::database::overlay::layer_stamps::LayerStamps;

impl Store {
    /// Run `read` on this store so every row it uses comes from one state (server spec rule 54): a write that commits
    /// while it reads is not in its answer, and the next call sees it. A bracket of stamp reads (`read_settled`),
    /// since the store has no read snapshot: it takes no writer lock and writes nothing, so it works on a reader.
    /// `read` may run up to `STATE_READ_TRIES` times. On an overlay write handle the states are the stack's, top
    /// layer first.
    pub fn read_one_state<T>(
        &self,
        mut read: impl FnMut(&Store) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        read_settled(|| self.layer_stamps(), || read(self))
    }
}
