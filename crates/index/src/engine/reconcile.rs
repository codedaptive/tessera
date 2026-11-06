//! `reconcile`: classify every candidate of a sync, reading and hashing on the extraction pool.

use std::path::Path;

use super::classify_path::classify_path;
use ::repo_state::engine::path_change::PathChange;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_plan::SyncPlan;
use crate::run_extraction_pool;

/// Runs `classify_path` for each of `candidates` on `threads` threads (`window` ahead of the gathering, as for
/// extraction) and gathers the verdicts into a plan, in candidate order. Reading and hashing every file of a large
/// tree is the cost of a whole-tree sync, so it is spread like extraction is.
pub(super) fn reconcile(
    root: &Path,
    candidates: &[SyncCandidate],
    threads: usize,
    window: usize,
) -> SyncPlan {
    let mut plan = SyncPlan::default();
    let classify = |i: usize| {
        let c = &candidates[i];
        classify_path(root, &c.path, c.tracked_hash.as_deref(), c.in_scope)
    };
    run_extraction_pool(candidates.len(), threads, window, classify, |i, change| {
        let path = candidates[i].path.clone();
        match change {
            PathChange::Added => plan.added.push(path),
            PathChange::Modified => plan.modified.push(path),
            PathChange::Removed => plan.removed.push(path),
            PathChange::Unchanged => plan.unchanged += 1,
            PathChange::Absent => {}
            PathChange::Unreadable(err) => plan.unreadable.push((path, err)),
        }
        true
    });
    plan
}
