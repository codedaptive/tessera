//! `fold_stamp`: record the revision a fold landed, after its paths are synced.
//!
//! Proven by the ZITs `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_claims_no_revision_and_folds_again`
//! (crates/tessera/tests/sync/overlay_engine.rs), and `zit_seed_catch_up_closes_a_killed_index_state`
//! (crates/tessera/tests/sync/seed_catch_up_fold.rs).

use std::collections::BTreeSet;
use std::path::Path;

use super::fold_plan::FoldPlan;
use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::engine::close_index_state;
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::Vcs;
use ::store::{Store, StoreBatch};

/// Finishes the fold's job (`Store::finish_index_job`, server spec rules 52 and 56) with, in its one transaction, the
/// dirty set under `plan.head` (the plan's dirty paths, those dirty now, and `failed`, sorted without repeats, in the
/// `{"commit", "paths"}` shape `indexed_dirty_paths` reads), `plan.head` as the base's commit, an empty
/// `FOLD_IN_KEY`, and, when the fold reconciled the whole tree (`plan.changes.full_rescan`), the repair of a killed
/// full index's `indexing` state (`close_index_state`; its sync, a step of this job, leaves it here): the stamp, its
/// dirty set, the cleared fold mark, the closed index state, the raised write count and the cleared incomplete mark
/// land together or not at all. A fold of named paths writes no index state. `updated_at` stamps the metadata.
pub(super) fn fold_stamp(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    plan: &FoldPlan,
    failed: &[String],
    updated_at: i64,
) -> Result<(), OverlayError> {
    let now = vcs.dirty_paths(root).map_err(OverlayError::Vcs)?;
    let dirty: BTreeSet<&str> = plan.dirty.iter().chain(&now).chain(failed).map(String::as_str).collect();
    let state = serde_json::json!({ "commit": plan.head.0, "paths": dirty }).to_string();
    let mut metadata =
        vec![(INDEXED_DIRTY_PATHS_KEY, state.as_str()), (INDEXED_AT_COMMIT_KEY, plan.head.0.as_str()), (FOLD_IN_KEY, "")];
    metadata.extend(plan.changes.full_rescan.then(|| close_index_state(store)).flatten());
    store.finish_index_job(&StoreBatch::default(), &metadata, updated_at).map_err(OverlayError::Store)?;
    Ok(())
}
