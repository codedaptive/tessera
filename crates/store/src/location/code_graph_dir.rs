//! `code_graph_dir`: alias of `index_dir`.

use std::path::{Path, PathBuf};

use super::index_dir::index_dir;

/// Alias of `index_dir`, kept until the callers in other zones switch; Part B2 removes it.
pub fn code_graph_dir(project_root: &Path) -> PathBuf {
    index_dir(project_root)
}
