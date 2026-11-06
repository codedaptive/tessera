//! The initialized index shared by server selection and CLI upward path resolution.

use crate::shared::git::resolve_path;
use crate::store::location::is_initialized;
use std::path::{Path, PathBuf};

/// The fork's `findNearestCodeGraphRoot`: checks the starting directory, then each parent including
/// the filesystem root. Only the owner's schema-aware initialization probe admits an index;
/// an empty data folder, interrupted schema-less database, or foreign file does not capture the walk.
/// Lexical normalization keeps symlink spellings and their ancestor chain, even with a missing tail.
pub fn nearest_index_root(path: &Path) -> Option<PathBuf> {
    resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    )
    .ancestors()
    .find(|dir| is_initialized(dir))
    .map(Path::to_path_buf)
}
