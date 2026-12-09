//! `sibling_indexes`: the worktrees of a repository as the nearest-sibling choice sees them.

use std::path::Path;

use host_lock::writer::REBUILD_LOCK_FILE;
use repo_state::{GitWorktreeEntry, SiblingIndex};
use store::location::{database_path_in, is_initialized_in};
use store::{Store, StoreError};

use super::is_seed_source;
use crate::folder::{index_folder, lock_path_in};

/// Each of `entries` with its HEAD and whether its index in `folder` may be seeded from (`is_seed_source`: a
/// database file, an index schema, no rebuild held by `rebuild_held`, no `rebuild.pid` file in that folder, and a
/// database that is not an overlay, SPEC rule 11). The database is opened to ask for an overlay only when the other
/// four conditions admit it. A worktree indexed only under another folder name has no index here (SPEC rule 39).
/// `folder` None is the default folder (`index_folder`). The fork's `hasCompleteIndex` filter (seed.ts:223-235,
/// :368), with `is_seed_source`'s rule in place of `index_state = complete`.
pub fn sibling_indexes(
    entries: &[GitWorktreeEntry],
    rebuild_held: &dyn Fn(&Path) -> bool,
    folder: Option<&str>,
) -> Vec<SiblingIndex> {
    let data_folder = index_folder(folder);
    let data_folder = data_folder.as_deref();
    entries
        .iter()
        .map(|entry| {
            let database = database_path_in(&entry.path, data_folder);
            let has_database = database.is_file();
            let initialized = is_initialized_in(&entry.path, data_folder);
            let held = rebuild_held(&entry.path);
            let rebuilding = lock_path_in(&entry.path, folder, REBUILD_LOCK_FILE).exists();
            SiblingIndex {
                worktree: entry.path.clone(),
                commit: entry.head.clone(),
                indexed: is_seed_source(
                    has_database,
                    initialized,
                    held,
                    rebuilding,
                    has_database && initialized && !held && !rebuilding && is_overlay(&database),
                ),
            }
        })
        .collect()
}

/// True when the reader open of `database` refuses it as an overlay (`StoreError::OverlayNeedsBase`), at any
/// recorded schema version. Any other answer is false, the opened store dropped at once; a file with no recorded
/// version answers `StoreError::SchemaVersion` and is not an overlay here.
fn is_overlay(database: &Path) -> bool {
    matches!(Store::open_reader(database), Err(StoreError::OverlayNeedsBase { .. }))
}
