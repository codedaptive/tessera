//! `code_graph_dir_in`: alias of `index_dir_in`.

use std::path::{Path, PathBuf};

use super::index_dir_in::index_dir_in;

/// Alias of `index_dir_in`, kept until the callers in other zones switch; Part B2 removes it.
pub fn code_graph_dir_in(project_root: &Path, folder: Option<&str>) -> PathBuf {
    index_dir_in(project_root, folder)
}
