//! `folder_is_sparse`: whether a layer's folder is a sparse working copy.
//!
//! No unit test: a stub with one constant answer; its test comes with the ccvcslib call.

use std::path::Path;

/// Answers "not sparse" for every folder until the workspace's ccvcslib pin moves to v0.6.3, whose sparse-working-copy
/// call this then becomes; until then every layer's walk is taken as a whole-tree walk.
pub(super) fn folder_is_sparse(_folder: &Path) -> bool {
    false
}
