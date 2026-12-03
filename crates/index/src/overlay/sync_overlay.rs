//! `sync_overlay`: sync an overlay's changed files into it and finish its job, clearing its build mark and recording
//! its commit.
//!
//! Proven by the ZITs `zit_overlay_build_writes_only_the_changed_files` and
//! `zit_overlay_build_stopped_partway_is_finished_by_finish_overlay` (crates/tessera/tests/sync/overlay_engine.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_changes::overlay_changes;
use super::overlay_error::OverlayError;
use super::OVERLAY_BUILD_KEY;
use crate::{now_ms, sync_paths, IndexOptions, IndexProgress, NoSearchSink, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs};
use ::store::{Store, StoreBatch};

/// Syncs into `handle`, the overlay write handle, only the paths `overlay_changes` names for the working copy at
/// `folder` relative to `base` (the base's commit): edits and adds become overlay rows, deletes become tombstones
/// (the handle's file delete). Only when the sync succeeded and was not cancelled does it finish the overlay's job
/// (`Store::finish_index_job` on the handle: the overlay's write count raised and its incomplete mark cleared, server
/// spec rules 52 and 56), clearing `OVERLAY_BUILD_KEY` and recording `INDEXED_AT_COMMIT_KEY` as the layer's own commit
/// (the revision checked out at `folder`) in that one last write, stamped `options.indexed_at` or the clock; otherwise
/// both marks stay and the build is finished later.
///
/// The commit is read before the change set: `overlay_changes` reads it again, so if HEAD moves between the two reads
/// the recorded commit is the older one, and a layer above diffs from an older commit and takes in more paths than it
/// needs, never fewer.
///
/// The sync runs with the project's scan config (`project_scan_config` of `folder`, or `options.scan` when set), as
/// the base's syncs do; with resolution off, since the handle refuses row-id resolution writes
/// (`StoreError::RowIdOnOverlay`); with git off, since this function writes the layer's commit itself; as a job step
/// (`job_step`), since `build_overlay` begins the job and this function finishes it; and with no search sink, since
/// the sidecar opens beside the store path and would sit beside the overlay file.
pub(super) fn sync_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let head = vcs.revision(folder).map_err(OverlayError::Vcs)?;
    let changes = overlay_changes(vcs, folder, base, &|path| folder.join(path).symlink_metadata().is_ok())
        .map_err(OverlayError::Vcs)?;
    let sync_options = IndexOptions {
        scan: Some(::watcher::project_index::project_scan_config(folder, options.scan.as_ref())),
        resolve: false,
        git: None,
        job_step: true,
        ..options.clone()
    };
    let result = sync_paths(folder, handle, &changes, &sync_options, None, &mut NoSearchSink, progress, cancel)
        .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        let updated_at = options.indexed_at.unwrap_or_else(now_ms);
        handle
            .finish_index_job(
                &StoreBatch::default(),
                &[(OVERLAY_BUILD_KEY, ""), (INDEXED_AT_COMMIT_KEY, head.0.as_str())],
                updated_at,
            )
            .map_err(OverlayError::Store)?;
    }
    Ok(result)
}
