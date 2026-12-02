//! `LayerStamps`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside
//! `database`), so a `LayeredStore` can read its base's stamps whatever the base is. Code outside
//! the crate cannot name it, as `LayerDepth`.
//! No sibling test: a trait with no behaviour of its own. Its impls' values are proved by `zit_layer_stamps`
//! (`index_state/layer_stamps_tests.rs`) and `zit_layered_layer_stamps` (`overlay/layered_layer_stamps_tests.rs`).

use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerState;

/// The stamps `read_settled` compares to tell whether a write transaction committed or a state key changed while a
/// read ran.
pub trait LayerStamps {
    /// One `(revision, state)` per layer, top layer first: the layer's raw `Store::revision` counter, which moves on
    /// every committed write transaction (a job commits in many), and its `LayerState`, which also catches a
    /// `set_metadata` commit to one of the three keys it reads (`INDEXED_AT_COMMIT_KEY`, `WRITE_COUNT_KEY`,
    /// `INDEX_INCOMPLETE_KEY`), though that moves no revision; a `set_metadata` commit to any other key moves no
    /// stamp. Raw: no pin is checked, so a base that moved shows as a moved stamp rather than an error.
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState)>, StoreError>;
}
