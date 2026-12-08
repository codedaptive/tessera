//! `folder_is_sparse`: whether a layer's folder holds the whole tree, a sparse checkout, or cannot be told.

use std::path::Path;

use super::folder_sparseness::FolderSparseness;
use ::repo_state::{Vcs, VcsError};

/// Asks `vcs` whether `folder` is a sparse checkout. `Ok(false)` is `Whole`, and so is `NotAWorkingCopy`: a folder
/// with no version control has no sparse checkout. `Ok(true)` is `Sparse`. Any other error is `Unknown`.
pub(super) fn folder_is_sparse(vcs: &dyn Vcs, folder: &Path) -> FolderSparseness {
    match vcs.is_sparse(folder) {
        Ok(false) | Err(VcsError::NotAWorkingCopy) => FolderSparseness::Whole,
        Ok(true) => FolderSparseness::Sparse,
        Err(_) => FolderSparseness::Unknown,
    }
}
