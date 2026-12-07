//! `finish_git_index_state`: what a write that succeeded made the index hold, as metadata pairs.

use std::collections::BTreeSet;
use std::path::Path;

use super::{git_changed_paths, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::Vcs;

/// The fork's `finishGitIndexState`, for a build or sync that `begin_git_index_state` started and that succeeded:
/// returns the metadata pairs; its caller decides how they are written: in the job's finishing write
/// (`Store::finish_index_job`), with `Store::set_metadata` when the sync is one step of its caller's job, or, in
/// `finish_sync` when the sync set no mark, only those whose stored value differs.
/// Empty when the snapshot has no dirty set or
/// `vcs` cannot answer now. Otherwise the dirty set first, under `INDEXED_DIRTY_PATHS_KEY`: the snapshot's, plus what
/// `vcs` reports changed now (an edit made during the write), plus `retries` (files that failed and must be looked at
/// again), sorted, under the commit a full write reached (HEAD as it was at the start) or the stamp a partial one
/// kept; then, for a full write only, that commit under `INDEXED_AT_COMMIT_KEY`. The set comes before the stamp: a
/// reader rejects a set whose commit does not match the stamp, so a write torn between the two fails closed.
pub fn finish_git_index_state(
    vcs: &dyn Vcs,
    root: &Path,
    snapshot: &GitIndexSnapshot,
    full: bool,
    retries: &[String],
) -> Vec<(&'static str, String)> {
    let (Some(dirty), Some(after)) = (&snapshot.dirty, git_changed_paths(vcs, root)) else {
        return Vec::new();
    };
    let commit = if full { &snapshot.head } else { &snapshot.stamp };
    let paths: BTreeSet<&str> = dirty.iter().chain(&after).chain(retries).map(String::as_str).collect();
    let state = serde_json::json!({ "commit": commit, "paths": paths });
    let mut pairs = vec![(INDEXED_DIRTY_PATHS_KEY, state.to_string())];
    if full {
        pairs.push((INDEXED_AT_COMMIT_KEY, commit.clone()));
    }
    pairs
}
