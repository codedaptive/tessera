//! `LayerStamps`: a private supertrait of `OverlayBase`, so a `LayeredStore` can read its base's stamps whatever
//! the base is. Code outside the crate cannot name it, as `LayerDepth`.

use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerState;

/// The stamps `read_settled` compares to tell whether a commit landed while a read ran.
pub trait LayerStamps {
    /// One `(revision, state)` per layer, top layer first: the layer's raw `Store::revision` counter, which moves on
    /// every committed write transaction (a job commits in many), and its `LayerState`, which also catches a
    /// `set_metadata` commit, which moves no revision. Raw: no pin is checked, so a base that moved shows as a
    /// moved stamp rather than an error.
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState)>, StoreError>;
}
