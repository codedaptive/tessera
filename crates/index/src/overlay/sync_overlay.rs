//! `sync_overlay`: sync an overlay's changed files into it and clear its build mark.
//!
//! Proven by the ZITs `zit_overlay_build_writes_only_the_changed_files` and
//! `zit_overlay_build_stopped_partway_is_finished_by_finish_overlay` (crates/tessera/tests/sync/overlay_engine.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_changes::overlay_changes;
use super::overlay_error::OverlayError;
use super::OVERLAY_BUILD_KEY;
use crate::{now_ms, sync_paths, IndexOptions, IndexProgress, NoSearchSink, SyncResult};
use ::repo_state::{Revision, Vcs};
use ::store::{Store, StoreBatch};

/// Syncs into `handle`, the overlay write handle, only the paths `overlay_changes` names for the working copy at
/// `folder` relative to `base` (the base's commit): edits and adds become overlay rows, deletes become tombstones
/// (the handle's file delete). Only when the sync succeeded and was not cancelled does it clear `OVERLAY_BUILD_KEY`,
/// as its last write, stamped `options.indexed_at` or the clock; otherwise the mark stays and the build is finished
/// later.
///
/// The sync runs with resolution off, since the handle refuses row-id resolution writes
/// (`StoreError::RowIdOnOverlay`); with git off, since the overlay records the base's content revision as its pin,
/// not a commit; and with no search sink, since the sidecar opens beside the store path and would sit beside the
/// overlay file.
pub(super) fn sync_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let changes = overlay_changes(vcs, folder, base, &|path| folder.join(path).symlink_metadata().is_ok())
        .map_err(OverlayError::Vcs)?;
    let sync_options = IndexOptions { resolve: false, git: None, ..options.clone() };
    let result = sync_paths(folder, handle, &changes, &sync_options, None, &mut NoSearchSink, progress, cancel)
        .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        let updated_at = options.indexed_at.unwrap_or_else(now_ms);
        handle
            .write_batch_with_metadata(&StoreBatch::default(), &[(OVERLAY_BUILD_KEY, "")], updated_at)
            .map_err(OverlayError::Store)?;
    }
    Ok(result)
}
