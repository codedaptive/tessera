//! `base_claim`: the revision a layer's base settles on, read without writing.
//!
//! Proven by the ZITs `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`
//! (crates/tessera/tests/sync/overlay_wire.rs) and `zit_request_layer_over_a_zone_layer_holds_only_the_request_changes`
//! (crates/tessera/tests/sync/overlay_stack.rs).

use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::OverlayBase;

/// The base's content revision and commit when it claims a settled revision: its content revision, then its
/// `INDEXED_AT_COMMIT_KEY` and `FOLD_IN_KEY`, then its content revision again; a commit recorded and non-empty, no
/// fold under way, and the same content revision before and after. Else `OverlayError::BaseMoving`. A base that is
/// itself a layer answers its own commit, which is empty while its build is under way. Store errors are
/// `OverlayError::Store`.
pub fn base_claim(base: &dyn OverlayBase) -> Result<(u64, String), OverlayError> {
    let pin = base.content_revision().map_err(OverlayError::Store)?;
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    let fold = base.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    let after = base.content_revision().map_err(OverlayError::Store)?;
    if commit.is_empty() || !fold.is_empty() || after != pin {
        return Err(OverlayError::BaseMoving);
    }
    Ok((pin, commit))
}
