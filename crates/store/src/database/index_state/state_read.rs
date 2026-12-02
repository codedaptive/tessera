//! `StateRead`: an answer read from one state of the index, or the states that kept moving.

use crate::database::index_state::layer_state::LayerState;

/// The outcome of `Store::read_one_state` and `LayeredStore::read_one_state` (server spec rule 54). In both arms
/// `states` holds one `LayerState` per layer, top layer first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateRead<T> {
    /// The read's value, read wholly within `states`: no commit landed on any layer while it read.
    Read { value: T, states: Vec<LayerState> },
    /// Every one of `STATE_READ_TRIES` tries saw a commit land while it read, so no value is returned: never rows of
    /// two states. `states` are the last ones seen; the caller answers incomplete-index or stale.
    Unsettled { states: Vec<LayerState> },
}
