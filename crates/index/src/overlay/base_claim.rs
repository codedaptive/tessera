//! `base_claim`: the revision a layer's base settles on, read without writing.
//!
//! Proven by the tests `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`
//! and `zit_unsettled_refresh_over_incomplete_base_never_takes_a_pin` (crates/tessera/tests/sync/overlay_wire.rs), and
//! `zit_request_layer_over_a_zone_layer_holds_only_the_request_changes`
//! (crates/tessera/tests/sync/overlay_stack.rs).

use super::claimed_base::ClaimedBase;
use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::schema::INDEX_INCOMPLETE_KEY;
use ::store::OverlayBase;

/// The base's settled revision (`ClaimedBase`): reads its content revision, then its `INDEXED_AT_COMMIT_KEY`,
/// `FOLD_IN_KEY` and incomplete mark (`INDEX_INCOMPLETE_KEY`), then its content revision again. A commit that is not
/// recorded or is empty, a fold under way, or a content revision that moved between the two reads is
/// `OverlayError::BaseMoving`. The incomplete mark does not refuse: it is returned as `job_under_way`. A job keeps the
/// base's last finished commit until it finishes (server spec rule 56), so the mark, not the commit, says its rows are
/// mid-job; callers refuse a job under way wherever they take a new pin, and keep an existing pin that still equals the
/// base's content revision. A full index answers from its own metadata rows. A base that is itself a layer answers
/// through its merged metadata: its own commit, which is empty while its build is under way, and its own incomplete
/// mark, else its base's, so a layer over a base mid-job reports a job under way too. Store errors are
/// `OverlayError::Store`.
pub fn base_claim(base: &dyn OverlayBase) -> Result<ClaimedBase, OverlayError> {
    let pin = base.content_revision().map_err(OverlayError::Store)?;
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    let fold = base.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    let job_under_way = base.metadata(INDEX_INCOMPLETE_KEY).map_err(OverlayError::Store)?.is_some();
    let after = base.content_revision().map_err(OverlayError::Store)?;
    if commit.is_empty() || !fold.is_empty() || after != pin {
        return Err(OverlayError::BaseMoving);
    }
    Ok(ClaimedBase { pin, commit, job_under_way })
}
