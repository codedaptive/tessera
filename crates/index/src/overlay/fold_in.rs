//! `fold_in`: bring a base index up to the revision that landed, syncing only the paths that changed.
//!
//! Proven by the ZITs `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_claims_no_revision_and_folds_again`
//! (crates/tessera/tests/sync/overlay_engine.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::fold_start::fold_start;
use super::fold_stamp::fold_stamp;
use super::overlay_error::OverlayError;
use crate::{now_ms, sync_paths, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::Vcs;
use ::search::SearchSink;
use ::store::Store;

/// Folds what landed at `root` into `store`, the base index: the paths changed between the commit the base records
/// and the revision checked out now, plus the uncommitted paths it held and those dirty now, are synced with
/// `sync_paths`; then the landed revision is recorded. `None` when the base already records the revision checked out
/// and no fold is under way. Rows go first and the landed revision is recorded last, only after those paths are
/// synced and only when the sync succeeded and was not cancelled. Before the first row the base stops claiming its
/// old revision, so an unfinished fold leaves it claiming none; a layer over it goes stale once the fold's first row
/// moves the base's content revision. No layer reads the empty claim yet; a layer catch-up is meant to. The next
/// `fold_in` syncs the same paths again. The sync runs with `options.git` off, since this function owns the
/// git keys; `options.indexed_at`, or the clock, stamps the metadata. `OverlayError::NoRevision` means there is no
/// set of paths to fold, and the caller runs a whole-tree sync.
pub fn fold_in(
    root: &Path,
    store: &Store,
    vcs: &dyn Vcs,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, OverlayError> {
    let updated_at = options.indexed_at.unwrap_or_else(now_ms);
    let Some(plan) = fold_start(store, vcs, root, updated_at)? else {
        return Ok(None);
    };
    let sync_options = IndexOptions { git: None, ..options.clone() };
    let result = sync_paths(root, store, &plan.changes, &sync_options, None, search, progress, cancel)
        .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        fold_stamp(store, vcs, root, &plan, &result.failed, updated_at)?;
    }
    Ok(Some(result))
}
