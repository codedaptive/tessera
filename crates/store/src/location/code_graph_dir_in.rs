//! `code_graph_dir_in`: the project's data directory for a given data-folder name.

use std::path::{Path, PathBuf};

use super::database_path_in::database_path_in;

/// The project's data directory for `folder` (the name as `CODEGRAPH_DIR` would carry it, under the naming
/// policy of `database_path_in`). Resolving the path creates nothing.
pub fn code_graph_dir_in(project_root: &Path, folder: Option<&str>) -> PathBuf {
    // database_path_in owns the naming policy and always appends the database filename.
    let mut path = database_path_in(project_root, folder);
    path.pop();
    path
}
