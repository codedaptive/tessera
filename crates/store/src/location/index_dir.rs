//! `index_dir`: the project's index directory under the existing location policy.

use std::path::{Path, PathBuf};

use super::index_dir_in::index_dir_in;

/// The project's index directory for the folder `CCTING_DIR` names (read on every call; a value that is not
/// valid UTF-8 counts as unset): `index_dir_in` with that value. Resolving the path creates nothing.
pub fn index_dir(project_root: &Path) -> PathBuf {
    index_dir_in(project_root, std::env::var("CCTING_DIR").ok().as_deref())
}
