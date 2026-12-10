//! `code_graph_dir`: the project's data directory under the existing location policy.

use std::path::{Path, PathBuf};

use super::code_graph_dir_in::code_graph_dir_in;

/// The project's data directory for the folder `CCTING_DIR` names (read on every call; a value that is not
/// valid UTF-8 counts as unset): `code_graph_dir_in` with that value. Resolving the path creates nothing.
pub fn code_graph_dir(project_root: &Path) -> PathBuf {
    code_graph_dir_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
}
