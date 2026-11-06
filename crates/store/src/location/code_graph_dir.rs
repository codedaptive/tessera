//! `code_graph_dir`: the project's data directory under the existing location policy.

use std::path::{Path, PathBuf};

use super::database_path::database_path;

/// The project's data directory, honoring the live `CODEGRAPH_DIR` and WSL naming policy.
/// Resolving the path creates nothing.
pub fn code_graph_dir(project_root: &Path) -> PathBuf {
    // database_path owns the naming policy and always appends the database filename.
    let mut path = database_path(project_root);
    path.pop();
    path
}
