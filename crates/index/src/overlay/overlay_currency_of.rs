//! `overlay_currency_of`: read whether a layer is current, marked or stale, without writing.
//!
//! Proven by the tests `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`,
//! `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_overlay_without_own_commit_reads_stale`, and over an incomplete or unrecorded base by
//! `zit_unsettled_currency_uses_the_layer_completion` (crates/tessera/tests/sync/overlay_wire.rs).

use super::overlay_currency::OverlayCurrency;
use super::{FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, LayeredStore, StoreError, SyncReads};

/// The currency of `layer`, read from its build mark, its own completion (`LayeredStore::own_completion`), its own
/// commit (`LayeredStore::own_metadata`) and the merged fold key; each read checks the pin first. A stale or missing pin
/// (`StoreError::StaleLayer`: the base's content revision moved, server spec rule 11 "No mixed revisions") is `Stale`.
/// `OVERLAY_BUILD_KEY` reading "1" is `Marked`. A layer whose own last job did not finish or that records none (not
/// `IndexCompletion::Complete`; `Unrecorded` is a layer made before server spec rule 56) is `Stale`, so it is rebuilt.
/// The base's incomplete mark is not a move: a base job cut short that wrote rows moves the pin, and one that wrote
/// none leaves the layer's rows matching it, so the stack's completion (`LayeredStore::completion`) is never read
/// here; it only labels answers `incomplete-index` (rule 56). An empty or absent own `INDEXED_AT_COMMIT_KEY` is
/// `Stale`: the layer writes its own commit with every completed sync and empties it while a build is under way, so an
/// empty one is a build that did not complete; the base's commit is never read here, so a layer with no commit of its
/// own is not taken as current from the base's. A non-empty `FOLD_IN_KEY` (a merged read) is `Stale`: the layer never
/// writes that key, so it is the base's, folding. Else `Current`. This reads only the layer, so callers check the
/// base's claim with `base_claim` (`catch_up_overlay` and the builder's `read_layer_currency` do): the claim refuses an
/// empty base commit, a fold or a moving revision, and callers refuse a base job under way only where they take a new
/// pin. Any other store error is returned. It only reads, so a read-only layer (`LayeredStore::open_reader`) serves.
pub fn overlay_currency_of(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    match read_currency(layer) {
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        answer => answer,
    }
}

/// The currency from the build mark, the layer's own completion, its own commit and the merged fold key; a stale pin is
/// the error the first read returns.
fn read_currency(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    if layer.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1") {
        return Ok(OverlayCurrency::Marked);
    }
    if layer.own_completion()? != IndexCompletion::Complete {
        return Ok(OverlayCurrency::Stale);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let fold = layer.metadata(FOLD_IN_KEY)?.unwrap_or_default();
    if commit.is_empty() || !fold.is_empty() {
        return Ok(OverlayCurrency::Stale);
    }
    Ok(OverlayCurrency::Current)
}
