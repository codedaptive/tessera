//! `fold_stamp`: record the revision a fold landed, after its paths are synced.
//!
//! Proven by the tests `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_keeps_its_last_revision_under_its_marks_and_folds_again`
//! (crates/tessera/tests/sync/overlay_engine.rs), `zit_done15_seed_catch_up_closes_a_left_over_incomplete_mark`
//! (crates/tessera/tests/sync/seed_catch_up_fold.rs), and
//! `zit_a_catch_up_sees_an_info_exclude_edit_made_while_nothing_watched`
//! (crates/tessera/tests/sync/scope_digest_catch_up.rs).

use std::collections::BTreeSet;
use std::path::Path;

use super::fold_plan::FoldPlan;
use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::engine::close_index_state;
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
use ::repo_state::Vcs;
use ::store::{Store, StoreBatch};

/// Finishes the fold's job (`Store::finish_index_job`, server spec rules 52 and 56) with, in its one transaction, the
/// dirty set under `plan.head` (the plan's dirty paths, those dirty now, and `failed`, sorted without repeats, in the
/// `{"commit", "paths"}` shape `indexed_dirty_paths` reads), `plan.head` as the base's commit, an empty
/// `FOLD_IN_KEY`, and, when the fold reconciled the whole tree (`plan.changes.full_rescan`), the repair of a killed
/// full index's `indexing` state (`close_index_state`; its sync, a step of this job, leaves it here) and the scope
/// digest read at the fold's start (`plan.scope_digest`, under `SCOPE_DIGEST_KEY`, server spec rule 11) and the
/// not-indexed counts of its sync's whole-tree walk (`not_indexed`, server spec rule 46): the stamp, its dirty set,
/// the cleared fold mark, the closed index state, the digest, the counts, the raised write count and the cleared
/// incomplete mark land together or not at all. A fold of named paths writes no index state and keeps the stored digest, which its start
/// found unchanged, and the stored counts. `updated_at` stamps the metadata.
pub(super) fn fold_stamp(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    plan: &FoldPlan,
    failed: &[String],
    not_indexed: Option<&[(&'static str, String); 2]>,
    updated_at: i64,
) -> Result<(), OverlayError> {
    let now = vcs.dirty_paths(root).map_err(OverlayError::Vcs)?;
    let dirty: BTreeSet<&str> = plan.dirty.iter().chain(&now).chain(failed).map(String::as_str).collect();
    let state = serde_json::json!({ "commit": plan.head.0, "paths": dirty }).to_string();
    let mut metadata =
        vec![(INDEXED_DIRTY_PATHS_KEY, state.as_str()), (INDEXED_AT_COMMIT_KEY, plan.head.0.as_str()), (FOLD_IN_KEY, "")];
    if plan.changes.full_rescan {
        metadata.extend(close_index_state(store));
        metadata.push((SCOPE_DIGEST_KEY, plan.scope_digest.as_str()));
        metadata.extend(not_indexed.into_iter().flatten().map(|(key, value)| (*key, value.as_str())));
    }
    store.finish_index_job(&StoreBatch::default(), &metadata, updated_at).map_err(OverlayError::Store)?;
    Ok(())
}
