//! `LayerState`: one layer's index state, as a read saw it.
//! No sibling test: a plain struct. `zit_layer_stamps` (`layer_stamps_tests.rs`) proves the values a store fills in.

use crate::database::index_state::index_completion::IndexCompletion;
use crate::database::layered::LayerId;

/// What one layer of the index showed about its state when an answer was read from it (server spec rules 52 to 54).
/// `StateRead` carries one per layer, so an answer can say which state of which layer it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerState {
    /// The layer: its database file.
    pub layer: LayerId,
    /// The version-control revision the layer records under `INDEXED_AT_COMMIT_KEY`, as stored; `None` when none was
    /// ever recorded. The index writes it empty while a full write is in flight.
    pub recorded_revision: Option<String>,
    /// The layer's write count (`Store::write_count`).
    pub writes: u64,
    /// Whether the layer's last job finished (`Store::completion`).
    pub completion: IndexCompletion,
}
