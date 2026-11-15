//! `sibling_indexes`: the worktrees of a repository as the nearest-sibling choice sees them.

use std::path::Path;

use host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
use repo_state::{GitWorktreeEntry, SiblingIndex};
use store::location::{database_path, is_initialized};

use super::is_seed_source;

/// Each of `entries` with its HEAD and whether its index may be seeded from (`is_seed_source`: a database file,
/// an index schema, no rebuild held by `rebuild_held`, no `rebuild.pid` file). The fork's `hasCompleteIndex`
/// filter (seed.ts:223-234, :368), with `is_seed_source`'s interim rule in place of `index_state = complete`.
pub fn sibling_indexes(
    entries: &[GitWorktreeEntry],
    rebuild_held: &dyn Fn(&Path) -> bool,
) -> Vec<SiblingIndex> {
    entries
        .iter()
        .map(|entry| SiblingIndex {
            worktree: entry.path.clone(),
            commit: entry.head.clone(),
            indexed: is_seed_source(
                database_path(&entry.path).is_file(),
                is_initialized(&entry.path),
                rebuild_held(&entry.path),
                writer_pid_path(&entry.path, REBUILD_LOCK_FILE).exists(),
            ),
        })
        .collect()
}
