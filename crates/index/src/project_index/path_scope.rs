//! `path_scope`: the scope reading of named paths for the index in the default folder. No sibling test: one call
//! of `path_scope_in`, whose own allowance and integration tests cover it.

use std::path::Path;

use super::path_scope_in;
use crate::ScopeVerdict;

/// `path_scope_in` with no folder named: the default folder.
pub fn path_scope(root: &Path, paths: &[String]) -> Vec<ScopeVerdict> {
    path_scope_in(root, paths, None)
}
