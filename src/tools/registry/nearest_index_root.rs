//! `nearest_index_root`: the index a path is answered from.

use std::path::{Path, PathBuf};

use crate::shared::git::canonical_path;
use crate::store::location::database_path;

/// The fork's `findNearestCodeGraphRoot`: the nearest directory at or above `path` (absolute) holding an index
/// file (`database_path`), canonical; `None` when no directory up to the file-system root does.
///
/// The fork's `selectIndexRoot` adds rules on top of this walk (a sub-project index inside a git worktree does not
/// shadow the worktree's own; with a builder, an index above a repository nested around the path is not the
/// path's). Those are the server lane's to decide with its builder; this is the plain walk.
pub fn nearest_index_root(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .find(|dir| database_path(dir).is_file())
        .map(canonical_path)
}
