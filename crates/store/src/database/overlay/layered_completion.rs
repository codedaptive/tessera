//! `LayeredStore::completion`: the folded answer, whether every layer's last job finished.

use super::layer_stamps::LayerStamps;
use super::layered_store::LayeredStore;
use super::stack_completion::stack_completion;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::IndexCompletion;

impl LayeredStore {
    /// The folded answer: every layer's own completion folded (`stack_completion`), once the pin is checked
    /// (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    /// `LayeredStore::own_completion` is the top layer's own.
    pub fn completion(&self) -> Result<IndexCompletion, StoreError> {
        self.require_current_pin()?;
        Ok(stack_completion(self.layer_stamps()?.into_iter().map(|(_, state, _)| state.completion)))
    }
}
