//! `finish_git_index_state`: record what a write that succeeded made the index hold.

use std::collections::BTreeSet;
use std::path::Path;

use super::{git_changed_paths, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::store::Store;
use ::store::StoreError;
use ::repo_state::Vcs;

/// The fork's `finishGitIndexState`, run only after a build or sync that `begin_git_index_state` started has
/// succeeded. Records nothing when the snapshot has no dirty set or `vcs` cannot answer now. Otherwise the dirty set
/// becomes the snapshot's, plus what `vcs` reports changed now (an edit made during the write), plus `retries` (files
/// that failed and must be looked at again), sorted, under the commit a full write reached (HEAD as it was at the
/// start) or the stamp a partial one kept. The set is written before the stamp: a reader rejects a set whose commit
/// does not match the stamp, so a write torn between the two fails closed.
pub fn finish_git_index_state(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    snapshot: &GitIndexSnapshot,
    full: bool,
    retries: &[String],
    updated_at: i64,
) -> Result<(), StoreError> {
    let (Some(dirty), Some(after)) = (&snapshot.dirty, git_changed_paths(vcs, root)) else {
        return Ok(());
    };
    let commit = if full { &snapshot.head } else { &snapshot.stamp };
    let paths: BTreeSet<&str> = dirty.iter().chain(&after).chain(retries).map(String::as_str).collect();
    let state = serde_json::json!({ "commit": commit, "paths": paths });
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, &state.to_string(), updated_at)?;
    if full {
        store.set_metadata(INDEXED_AT_COMMIT_KEY, commit, updated_at)?;
    }
    Ok(())
}
