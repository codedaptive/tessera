//! The fork's shared index selection for calls with or without an index builder.

use super::git_root_by_stat::git_root_by_stat;
use ::shared::git::canonical_with_missing_tail;
use ::repo_state::classify_nested_repository;
use ::repo_state::NestedVerdict;
use ::repo_state::SystemGit;
use super::nearest_index_root;
use std::path::{Path, PathBuf};

/// Selects an initialized project root by the real location of `project_path`, preserving any missing tail.
/// In both contexts a subproject index below a git root is skipped in favor of the nearest index at or
/// above that root. Without a builder an ancestor's index may stand, even across a repository boundary.
/// With a builder, a candidate above a `.git` entry must belong to the same repository: a nested or
/// unknown git verdict selects nothing. A linked worktree may still borrow its own repository's index.
/// Only that boundary check runs git; ordinary calls use the shared schema-aware initialization probe.
pub fn select_index_root_for_call(project_path: &Path, has_builder: bool) -> Option<PathBuf> {
    let real = canonical_with_missing_tail(project_path);
    let mut candidate = nearest_index_root(&real)?;
    if let Some(git_root) = git_root_by_stat(&real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            candidate = nearest_index_root(&git_root)?;
        }
        if has_builder && git_root != candidate && git_root.starts_with(&candidate) {
            return match classify_nested_repository(&SystemGit, &real, &candidate) {
                NestedVerdict::NotNested => Some(candidate),
                NestedVerdict::Nested(_) | NestedVerdict::Unknown { .. } => None,
            };
        }
    }
    Some(candidate)
}
