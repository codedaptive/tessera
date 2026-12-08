//! `fold_in`: bring a base index up to the revision that landed, syncing the paths that changed (the whole tree
//! when one of them is a scope file or, on a resumed fold, the scope digest differs).
//!
//! Proven by the tests `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_keeps_its_last_revision_under_its_marks_and_folds_again`
//! (crates/tessera/tests/sync/overlay_engine.rs), `zit_seed_catch_up_a_dirty_gitignore_drops_the_rows_it_excludes`
//! and `zit_seed_catch_up_heals_a_zero_node_row_on_the_fold_path` (crates/tessera/tests/sync/seed_catch_up_fold.rs),
//! and `zit_a_folded_one_file_catch_up_leaves_the_sidecar_stamped_and_a_reopen_does_not_rebuild`
//! (crates/tessera/tests/sync/sidecar_catch_up.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::fold_start::fold_start;
use super::fold_stamp::fold_stamp;
use super::overlay_error::OverlayError;
use crate::project_index::{settle_search, sync_project_with_store_counted};
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::Vcs;
use ::search::search::corpus::SearchWriter;
use ::store::Store;

/// Folds what landed at `root` into `store`, the base index: the paths changed between the commit the base records and
/// the revision checked out now, plus the uncommitted paths it held, those dirty now and the paths of the wiped
/// zero-node rows `fold_start` heals, are synced with `sync_project_with_store_counted` (the project's scan config, and
/// `search`, the caller's search writer, fed), as a whole-tree reconcile when one of them is a scope file or, on a resumed
/// fold, the scope digest read at the fold's start differs from the base's (server spec rule 11); then the landed revision is
/// recorded, with that digest and the walk's not-indexed counts (server spec rule 46) after a whole-tree reconcile.
/// `None` when no fold is under way and HEAD is the base's commit, the scope digest
/// differs from the base's, or no path changed between the base's commit and the revision checked out now and no path
/// is dirty now or held (`fold_start` returns no plan; the caller's whole-tree sync handles it). Rows go first and the landed
/// revision is recorded last, only after those paths are synced and only when the sync succeeded and was not cancelled. Until then the base keeps naming its last finished
/// revision under the incomplete mark and the fold mark, so an unfinished fold leaves both set; `base_claim`, through
/// `catch_up_overlay` and the builder's `read_layer_currency`, reads either mark as a moved base. The next `fold_in`
/// syncs the same paths again. The
/// sync runs with `options.git` off, since this function owns the git keys, and as a job step (`job_step`), since the
/// fold is one job: `fold_start` begins it and `fold_stamp` finishes it, so a fold cut short leaves the base
/// incomplete (server spec rule 56). `options.indexed_at`, or the clock, stamps the metadata.
/// The finish moves the store's revision past the stamp the sync gave the sidecar, so once `fold_stamp` returns the
/// writer in `search` is stamped again at the store's revision; a warning from that stamp is in the result's warnings,
/// and the writer is then discarded and dropped (its discard warning added), so no writer whose batch failed goes back.
/// `OverlayError::NoRevision` means there is no set of paths to fold, or a base whose last job did not finish, and the
/// caller runs a whole-tree sync.
pub fn fold_in(
    root: &Path,
    store: &Store,
    vcs: &dyn Vcs,
    options: &IndexOptions,
    search: &mut Option<SearchWriter>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, OverlayError> {
    let updated_at = options.indexed_at.unwrap_or_else(now_ms);
    let Some(plan) = fold_start(store, vcs, root, updated_at)? else {
        return Ok(None);
    };
    let sync_options = IndexOptions { git: None, job_step: true, ..options.clone() };
    let (mut result, not_indexed) =
        sync_project_with_store_counted(root, store, search, &plan.changes, &sync_options, progress, cancel)
            .map_err(|error| OverlayError::Store(error.error))?;
    if result.success && !result.cancelled {
        fold_stamp(store, vcs, root, &plan, &result.failed, not_indexed.as_ref(), updated_at)?;
        stamp_after_finish(store, search, &mut result.warnings);
    }
    Ok(Some(result))
}

/// Stamps the writer in `search`, if any, at `store`'s revision now; on a warning, pushes it to `warnings` and
/// discards and drops the writer (`settle_search`), adding its discard warning.
fn stamp_after_finish(store: &Store, search: &mut Option<SearchWriter>, warnings: &mut Vec<String>) {
    let Some(warning) = search.as_mut().and_then(|writer| crate::stamp_batch(store, writer)) else {
        return;
    };
    warnings.push(warning);
    warnings.extend(settle_search(search.take(), store.path(), true).1);
}
