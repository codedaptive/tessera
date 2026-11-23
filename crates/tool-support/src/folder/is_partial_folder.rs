//! `is_partial_folder`: whether an index root holds only part of its repository.

use std::path::Path;

use super::{git_sparse_checkout, jj_sparse_prefixes};

/// Whether the working copy at `root` (the index root itself; no walk up to a parent) is sparse, so its index
/// covers only part of the repository. A jj working copy (`.jj/working_copy/tree_state` present) decides on its
/// own: partial when its sparse prefixes are a non-empty list without `""` (a full workspace records `[""]`), and
/// not partial when the file cannot be read or decoded. Otherwise git's sparse checkout decides. Cost per call: a
/// full git checkout a few stats, a git sparse checkout one git process, a jj working copy one read of
/// `tree_state` (about 1 MB for 13k files).
pub fn is_partial_folder(root: &Path) -> bool {
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !tree_state.exists() {
        return git_sparse_checkout(root);
    }
    std::fs::read(tree_state)
        .ok()
        .and_then(|bytes| jj_sparse_prefixes(&bytes))
        .is_some_and(|prefixes| !prefixes.is_empty() && !prefixes.iter().any(String::is_empty))
}
