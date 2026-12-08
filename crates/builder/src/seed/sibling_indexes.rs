//! `sibling_indexes`: the worktrees of a repository as the nearest-sibling choice sees them.

use std::path::Path;

use host_lock::writer::REBUILD_LOCK_FILE;
use repo_state::{GitWorktreeEntry, SiblingIndex};
use store::location::{database_path_in, is_initialized_in};

use super::is_seed_source;
use crate::folder::{index_folder, lock_path_in};

/// Each of `entries` with its HEAD and whether its index in `folder` may be seeded from (`is_seed_source`: a
/// database file, an index schema, no rebuild held by `rebuild_held`, no `rebuild.pid` file in that folder). A
/// worktree indexed only under another folder name has no index here (SPEC rule 39). `folder` None is the default
/// folder (`index_folder`). The fork's `hasCompleteIndex` filter (seed.ts:223-235, :368), with `is_seed_source`'s
/// interim rule in place of `index_state = complete`.
pub fn sibling_indexes(
    entries: &[GitWorktreeEntry],
    rebuild_held: &dyn Fn(&Path) -> bool,
    folder: Option<&str>,
) -> Vec<SiblingIndex> {
    let data_folder = index_folder(folder);
    let data_folder = data_folder.as_deref();
    entries
        .iter()
        .map(|entry| SiblingIndex {
            worktree: entry.path.clone(),
            commit: entry.head.clone(),
            indexed: is_seed_source(
                database_path_in(&entry.path, data_folder).is_file(),
                is_initialized_in(&entry.path, data_folder),
                rebuild_held(&entry.path),
                lock_path_in(&entry.path, folder, REBUILD_LOCK_FILE).exists(),
            ),
        })
        .collect()
}
