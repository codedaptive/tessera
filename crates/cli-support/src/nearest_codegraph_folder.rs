//! The index root a CLI command picks without opening an index.

use ::shared::git::resolve_path;
use ::store::location::database_path;
use std::path::{Path, PathBuf};

/// The nearest of `start` and its ancestors, up to the filesystem root, whose index data folder holds the index
/// file as a file (`database_path`: `.codegraph`, the `CODEGRAPH_DIR` folder, or `.codegraph-wsl` on a Windows
/// drive under WSL, with `tessera.db` in it). A data folder without the file, such as the machine state folder
/// `~/.codegraph`, does not count. `start` resolves against the current directory and is normalised lexically, as
/// `nearest_index_root` resolves it. It checks existence only and never opens a database: the server checks the
/// schema when the command asks it (server spec rule 39).
pub fn nearest_codegraph_folder(start: &Path) -> Option<PathBuf> {
    resolve_path(&std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")), start)
        .ancestors()
        .find(|dir| database_path(dir).is_file())
        .map(Path::to_path_buf)
}
