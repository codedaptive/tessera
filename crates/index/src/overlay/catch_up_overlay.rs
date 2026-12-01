//! `catch_up_overlay`: the writer's catch-up of a layer, building, finishing or rebuilding its overlay as needed,
//! against the revision its base claims (`base_claim`).
//!
//! Proven by the ZITs `zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base`,
//! `zit_overlay_plus_base_equals_one_index_synced_with_the_same_changes` and
//! `zit_writer_open_finishes_a_stopped_overlay_build` (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_claim::base_claim;
use super::build_overlay::build_overlay;
use super::finish_overlay::finish_overlay;
use super::overlay_currency::OverlayCurrency;
use super::overlay_currency_of::overlay_currency_of;
use super::overlay_error::OverlayError;
use crate::{IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{Revision, Vcs};
use ::store::{LayeredStore, OverlayBase, Store};

/// Brings the overlay at `overlay_path` over `base` up to date with the working copy at `folder`, and returns its
/// write handle (`LayeredStore::into_store`) with the sync it ran, if any.
///
/// First the base's claim is read (`base_claim`: its content revision, the pin, and its commit). A base with no
/// settled revision is `OverlayError::BaseMoving`, with nothing opened or written: the layer catches up once the base
/// records a revision.
/// Then: no overlay file is `LayeredStore::create` and `build_overlay` against that commit; an existing one is opened
/// and its `overlay_currency_of` decides. `Stale` is cleared (`LayeredStore::clear_overlay`) and built again; `Marked`
/// is finished (`finish_overlay`); `Current` is cleared and built again when `refresh` is set, since a rebuild picks up
/// working-copy edits the changed set no longer names (a file reverted to the base's content), else returned as is
/// with no sync.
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
    let (pin, commit) = base_claim(base.as_ref())?;
    let commit = Revision(commit);
    let layer = if overlay_path.is_file() {
        let layer = LayeredStore::open(overlay_path, base).map_err(OverlayError::Store)?;
        match overlay_currency_of(&layer).map_err(OverlayError::Store)? {
            OverlayCurrency::Marked => {
                let handle = layer.into_store();
                let result = finish_overlay(&handle, vcs, folder, &commit, options, progress, cancel)?;
                return Ok((handle, result));
            }
            OverlayCurrency::Current if !refresh => return Ok((layer.into_store(), None)),
            OverlayCurrency::Current | OverlayCurrency::Stale => {
                layer.clear_overlay().map_err(OverlayError::Store)?;
                layer
            }
        }
    } else {
        LayeredStore::create(overlay_path, base).map_err(OverlayError::Store)?
    };
    let (handle, result) = build_overlay(layer, pin, vcs, folder, &commit, options, progress, cancel)?;
    Ok((handle, Some(result)))
}
