//! `Store::completion`: whether the index's last job finished.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::index_completion::IndexCompletion;
use crate::database::search::read_counter::read_counter;
use crate::schema::{INDEX_INCOMPLETE_KEY, WRITE_COUNT_KEY};

impl Store {
    /// The folded read; `Store::own_completion` is the own read. From this store's own metadata, never a merged view
    /// (server spec rule 56): `Incomplete` when the incomplete mark is set, else `Complete` when a write count is
    /// recorded, else `Unrecorded`. An unreadable count is an error (`read_counter`). On an overlay write handle
    /// (`LayeredStore::into_store`) it folds every layer's state, each read from that layer's own metadata, once the
    /// pin is current (`LayeredStore::completion`); `Store::own_completion` is never folded.
    pub fn completion(&self) -> Result<IndexCompletion, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.completion();
        }
        if self.metadata(INDEX_INCOMPLETE_KEY)?.is_some() {
            return Ok(IndexCompletion::Incomplete);
        }
        Ok(match read_counter(self.rows().as_ref(), WRITE_COUNT_KEY)? {
            Some(_) => IndexCompletion::Complete,
            None => IndexCompletion::Unrecorded,
        })
    }
}
