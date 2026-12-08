//! The initialized index in a named data folder, for a request that carries its own `CODEGRAPH_DIR`.

use ::shared::git::resolve_path;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

/// The fork's `findNearestCodeGraphRoot`, for the data folder `folder` names (a request's raw `CODEGRAPH_DIR`;
/// None is unset, so the store's default folder (`.codegraph`, or `.codegraph-wsl` on a Windows drive under WSL),
/// never the server's own environment): checks the starting directory, then each parent including the filesystem
/// root. Only the owner's schema-aware initialization probe
/// admits an index; an empty data folder, interrupted schema-less database, or foreign file does not capture the
/// walk. Lexical normalization keeps symlink spellings and their ancestor chain, even with a missing tail.
pub fn nearest_index_root_in(path: &Path, folder: Option<&str>) -> Option<PathBuf> {
    resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    )
    .ancestors()
    .find(|dir| is_initialized_in(dir, folder))
    .map(Path::to_path_buf)
}
