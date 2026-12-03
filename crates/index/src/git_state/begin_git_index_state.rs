//! `begin_git_index_state`: record, before any file is read, what a write is about to make the index hold.

use std::collections::HashSet;
use std::path::Path;

use super::{git_changed_paths, indexed_dirty_paths, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::store::Store;
use ::store::StoreError;
use ::repo_state::Vcs;

/// The fork's `beginGitIndexState`, run before a build (`full`, every file) or a sync (`full` for a whole-tree
/// reconcile, not for named paths) reads a file. Takes HEAD (`vcs.revision`, empty when it cannot answer), the
/// stored stamp and the trusted dirty set, and the paths `vcs` reports changed now. A full write, or one where the
/// stored set or that answer is missing, clears both keys: until the pairs `finish_git_index_state` returns are written, the
/// index claims no commit, so an interrupted or failed write cannot claim a freshness it did not reach. A partial
/// write keeps the stamp and stores the prior dirty set plus the reported paths first, so a crash cannot forget an
/// uncommitted edit it was about to index. `updated_at` stamps the metadata rows (milliseconds since the epoch).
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
    match (&prior, &dirty) {
        (Some(_), Some(paths)) if !full => {
            let state = serde_json::json!({ "commit": stamp, "paths": paths });
            store.set_metadata(INDEXED_DIRTY_PATHS_KEY, &state.to_string(), updated_at)?;
        }
        _ => {
            store.set_metadata(INDEXED_AT_COMMIT_KEY, "", updated_at)?;
            store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", updated_at)?;
        }
    }
    Ok(GitIndexSnapshot { head, stamp, dirty })
}
