//! `catch_up_overlay`: the writer's catch-up of a layer, building, finishing or rebuilding its overlay as needed,
//! against the revision its base claims (`base_claim`).
//!
//! Proven by the tests `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`,
//! `zit_overlay_plus_base_equals_one_index_synced_with_the_same_changes`,
//! `zit_writer_open_finishes_a_stopped_overlay_build`, `zit_overlay_without_own_commit_reads_stale`,
//! `zit_unsettled_catch_up_keeps_a_current_layer`, `zit_unsettled_refresh_over_incomplete_base_never_takes_a_pin` and
//! `zit_catch_up_overlay_cancel_keeps_marks_until_completed` and `zit_rebuild_cut_after_clear_leaves_layer_incomplete`
//! (crates/tessera/tests/sync/overlay_wire.rs), and
//! `zit_scope_layer_edit_rebuilds_the_merged_view`,
//! `zit_scope_layer_codegraph_json_edit_rebuilds_the_merged_view`,
//! `zit_scope_layer_gitignore_edit_rebuilds_the_merged_view`, `zit_scope_layer_empty_digest_rebuilds_once` and
//! `zit_scope_stacked_layer_without_own_digest_rebuilds` (crates/tessera/tests/sync/layer_scope_catch_up.rs), and
//! `zit_layer_cleared_for_a_rebuild_keeps_no_counts_of_its_own`
//! (crates/tessera/tests/sync/layer_not_indexed_counts.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_claim::base_claim;
use super::build_overlay::build_overlay;
use super::finish_overlay::finish_overlay;
use super::layer_count_changes::LAYER_COUNT_KEYS;
use super::overlay_currency::OverlayCurrency;
use super::overlay_currency_of::overlay_currency_of;
use super::overlay_error::OverlayError;
use super::LAYER_SCOPE_DIGEST_KEY;
use crate::engine::scope_digest;
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{Revision, Vcs};
use ::store::{LayeredStore, OverlayBase, Store};

/// Brings the overlay at `overlay_path` over `base` up to date with the working copy at `folder`, and returns its
/// write handle (`LayeredStore::into_store`) with the sync it ran, if any.
///
/// First the base's claim is read (`base_claim`: its content revision, the pin, its commit, and whether a job is under
/// way on it). The claim is read before the overlay is opened or created because `LayeredStore::open` and
/// `LayeredStore::create` take `base` by value. A base with no settled revision is `OverlayError::BaseMoving`, with
/// nothing opened or written: the layer catches up once the base records a revision. Then: no overlay file is
/// `LayeredStore::create` and `build_overlay` against that commit, unless a job is under way on the base, which is
/// `OverlayError::BaseMoving` with nothing created. An existing one is opened and its `overlay_currency_of` decides.
/// `Marked` is finished (`finish_overlay`) at its same pin, whatever the base's incomplete mark. `Current` is returned
/// as is, with no sync and whatever the base's incomplete mark, only when `refresh` is not set and the layer's own
/// `LAYER_SCOPE_DIGEST_KEY` is recorded, not empty, and equal to `scope_digest` of `folder` now. Otherwise (`Stale`, or
/// `Current` needing a rebuild) the layer takes a new pin, so a job under way on the base is `OverlayError::BaseMoving`
/// with nothing written (server spec rule 56; the rebuild waits until the job finishes). Else the layer's job is begun
/// first (`LayeredStore::begin_index_job`, stamped `options.indexed_at` or the clock: the incomplete mark is the
/// rebuild's first write, rule 56, so a rebuild cut after the clear leaves the layer incomplete), then it is cleared
/// (`LayeredStore::clear_overlay_removing`, which also removes the layer's own not-indexed counts, so the merged read
/// answers the base's until the rebuild finishes) and built again (`build_overlay`, whose own begin repeats the mark
/// as an upsert). `refresh` asks for a rebuild, since one picks up working-copy edits the changed set no longer names
/// (a file reverted to the base's content); a layer with no digest reads as one whose scope changed, and a changed
/// digest means the scope files changed while nothing watched, so the rebuild walks the folder against the base (spec
/// rule 11, Scope files).
#[allow(clippy::too_many_arguments)] // the overlay, its base, the change source, refresh and sync's four: no natural grouping.
pub fn catch_up_overlay(
    overlay_path: &Path,
    base: Box<dyn OverlayBase>,
    vcs: &dyn Vcs,
    folder: &Path,
    refresh: bool,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(Store, Option<SyncResult>), OverlayError> {
    let claim = base_claim(base.as_ref())?;
    let commit = Revision(claim.commit);
    let layer = if overlay_path.is_file() {
        let layer = LayeredStore::open(overlay_path, base).map_err(OverlayError::Store)?;
        match overlay_currency_of(&layer).map_err(OverlayError::Store)? {
            OverlayCurrency::Marked => {
                let handle = layer.into_store();
                let result = finish_overlay(&handle, vcs, folder, &commit, options, progress, cancel)?;
                return Ok((handle, result));
            }
            OverlayCurrency::Current if !refresh && scope_unchanged(&layer, vcs, folder)? => {
                return Ok((layer.into_store(), None));
            }
            OverlayCurrency::Current | OverlayCurrency::Stale if claim.job_under_way => {
                return Err(OverlayError::BaseMoving);
            }
            OverlayCurrency::Current | OverlayCurrency::Stale => {
                layer.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(OverlayError::Store)?;
                layer.clear_overlay_removing(LAYER_COUNT_KEYS).map_err(OverlayError::Store)?;
                layer
            }
        }
    } else if claim.job_under_way {
        return Err(OverlayError::BaseMoving);
    } else {
        LayeredStore::create(overlay_path, base).map_err(OverlayError::Store)?
    };
    let (handle, result) = build_overlay(layer, claim.pin, vcs, folder, &commit, options, progress, cancel)?;
    Ok((handle, Some(result)))
}

/// Whether `layer` itself recorded a scope digest (`LAYER_SCOPE_DIGEST_KEY`, read with `LayeredStore::own_metadata`:
/// the top layer's own value, never a base layer's, so a layer with none reads `None`) that is not empty and equals
/// `scope_digest` of `folder` now.
fn scope_unchanged(layer: &LayeredStore, vcs: &dyn Vcs, folder: &Path) -> Result<bool, OverlayError> {
    let recorded = layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).map_err(OverlayError::Store)?;
    Ok(recorded.is_some_and(|digest| !digest.is_empty() && digest == scope_digest(vcs, folder)))
}
