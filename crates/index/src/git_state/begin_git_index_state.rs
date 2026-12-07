//! `begin_git_index_state`: take, before any file is read, the git state a write starts from.

use std::collections::HashSet;
use std::path::Path;

use super::{git_changed_paths, indexed_dirty_paths, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::store::Store;
use ::store::StoreError;
use ::repo_state::Vcs;

/// The fork's `beginGitIndexState`, run before a build (`full`, every file) or a sync (`full` for a whole-tree
/// reconcile, not for named paths) reads a file. Takes HEAD (`vcs.revision`, empty when it cannot answer), the
/// stored stamp and the trusted dirty set, and the paths `vcs` reports changed now. A partial write with a trusted
/// stored set and an answer from `vcs` keeps the stamp and stores the prior dirty set plus the reported paths first,
/// so a crash cannot forget an uncommitted edit it was about to index. Any other start writes nothing: the index is
/// to claim no commit until the pairs `finish_git_index_state` returns are written, so the snapshot's `clear` says the
/// stored commit or dirty set must be cleared (`clear_git_index_state`) before the write's first row, and is false
/// when both are already empty. The caller does that clear under its incomplete mark (server spec rule 56): a change
/// to the recorded revision in a job that writes rows never comes before the mark. `updated_at` stamps the metadata
/// row (milliseconds since the epoch).
pub fn begin_git_index_state(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    full: bool,
    updated_at: i64,
) -> Result<GitIndexSnapshot, StoreError> {
    let head = vcs.revision(root).map(|revision| revision.0).unwrap_or_default();
    let stamp = store.metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let prior = indexed_dirty_paths(store, &stamp)?;
    let dirty = git_changed_paths(vcs, root).map(|status| {
        let kept = if full { Vec::new() } else { prior.clone().unwrap_or_default() };
        let mut seen = HashSet::new();
        kept.into_iter().chain(status).filter(|p| seen.insert(p.clone())).collect::<Vec<_>>()
    });
    let clear = match (&prior, &dirty) {
        (Some(_), Some(paths)) if !full => {
            let state = serde_json::json!({ "commit": stamp, "paths": paths });
            store.set_metadata(INDEXED_DIRTY_PATHS_KEY, &state.to_string(), updated_at)?;
            false
        }
        _ => !stamp.is_empty() || !store.metadata(INDEXED_DIRTY_PATHS_KEY)?.unwrap_or_default().is_empty(),
    };
    Ok(GitIndexSnapshot { head, stamp, dirty, clear })
}
