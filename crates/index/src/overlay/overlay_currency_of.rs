//! `overlay_currency_of`: read whether a layer is current, marked or stale, without writing.
//!
//! Proven by the tests `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`,
//! `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_overlay_without_own_commit_reads_stale` (crates/tessera/tests/sync/overlay_wire.rs).

use super::overlay_currency::OverlayCurrency;
use super::{FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, LayeredStore, StoreError, SyncReads};

/// The currency of `layer`, read from its build mark, its completion, its own commit (`LayeredStore::own_metadata`)
/// and the merged fold key; each read checks the pin first. A stale or missing pin (`StoreError::StaleLayer`) is
/// `Stale`. `OVERLAY_BUILD_KEY` reading "1" is `Marked`. A layer whose own last job did not finish or that records none
/// (`LayeredStore::completion` not `IndexCompletion::Complete`; `Unrecorded` is an overlay made before server spec
/// rule 56) is `Stale`, so it is rebuilt. An empty or absent own `INDEXED_AT_COMMIT_KEY` is `Stale`: the layer writes
/// its own commit with every completed sync and empties it while a build is under way, so an empty one is a build that
/// did not complete; the base's commit is never read here, so a layer with no commit of its own is not taken as current
/// from the base's. A non-empty `FOLD_IN_KEY` (a merged read) is `Stale`: the layer never writes that key, so it is
/// the base's, folding. Else `Current`. This reads only the layer's own commit, so callers check the base's claim with
/// `base_claim` before opening the layer (`catch_up_overlay` and the builder's `read_layer_currency` do). Any other
/// store error is returned. It only reads, so a read-only layer (`LayeredStore::open_reader`) serves.
pub fn overlay_currency_of(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    match read_currency(layer) {
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        answer => answer,
    }
}

/// The currency from the build mark, the layer's completion, its own commit and the merged fold key; a stale pin is
/// the error the first read returns.
fn read_currency(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    if layer.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1") {
        return Ok(OverlayCurrency::Marked);
    }
    if layer.completion()? != IndexCompletion::Complete {
        return Ok(OverlayCurrency::Stale);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let fold = layer.metadata(FOLD_IN_KEY)?.unwrap_or_default();
    if commit.is_empty() || !fold.is_empty() {
        return Ok(OverlayCurrency::Stale);
    }
    Ok(OverlayCurrency::Current)
}
