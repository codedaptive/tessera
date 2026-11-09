//! Shared index selection with an injected git implementation for the repository boundary check.

use super::git_root_by_stat::git_root_by_stat;
use ::shared::git::canonical_with_missing_tail;
use ::repo_state::classify_nested_repository;
use ::repo_state::NestedVerdict;
use super::nearest_index_root;
use std::path::{Path, PathBuf};

/// Selection with the git used for the nested-repository check injected: production passes `SystemGit`;
/// tests pass a load-tolerant `Git`.
pub(crate) fn select_index_root_with_git(
    git: &dyn ::repo_state::Git,
    project_path: &Path,
    has_builder: bool,
) -> Option<PathBuf> {
    let real = canonical_with_missing_tail(project_path);
    let mut candidate = nearest_index_root(&real)?;
    if let Some(git_root) = git_root_by_stat(&real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            candidate = nearest_index_root(&git_root)?;
        }
        if has_builder && git_root != candidate && git_root.starts_with(&candidate) {
            return match classify_nested_repository(git, &real, &candidate) {
                NestedVerdict::NotNested => Some(candidate),
                NestedVerdict::Nested(_) | NestedVerdict::Unknown { .. } => None,
            };
        }
    }
    Some(candidate)
}
