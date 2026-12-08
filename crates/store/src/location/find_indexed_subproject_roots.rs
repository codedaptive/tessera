//! `find_indexed_subproject_roots`: indexed sub-project roots beneath a workspace root, in the data folder
//! `CODEGRAPH_DIR` names (`find_indexed_subproject_roots_in` with that folder).

use std::path::{Path, PathBuf};

use super::find_indexed_subproject_roots_in::find_indexed_subproject_roots_in;
use super::SubprojectScanOptions;

/// `find_indexed_subproject_roots_in` with the data folder `CODEGRAPH_DIR` names (read on every call; a value
/// that is not valid UTF-8 counts as unset). The scan rules are on `find_indexed_subproject_roots_in`.
pub fn find_indexed_subproject_roots(
    root: &Path,
    home: Option<&Path>,
    options: SubprojectScanOptions,
) -> Vec<PathBuf> {
    find_indexed_subproject_roots_in(
        root,
        home,
        options,
        std::env::var("CODEGRAPH_DIR").ok().as_deref(),
    )
}
