//! `nested_repository_below`: the nested repository a path is in, if any.

use std::path::Path;

use super::{classify_nested_repository, NestedRepository, NestedVerdict};
use crate::sync::Git;

/// The fork's `nestedRepositoryBelow`: `classify_nested_repository`'s repository when it is nested, or when git
/// failed only on the index root's side after the path's repository was found nested; `None` otherwise.
pub fn nested_repository_below(git: &dyn Git, start_path: &Path, index_root: &Path) -> Option<NestedRepository> {
    match classify_nested_repository(git, start_path, index_root) {
        NestedVerdict::Nested(repository) => Some(repository),
        NestedVerdict::Unknown { assumed_nested } => assumed_nested,
        NestedVerdict::NotNested => None,
    }
}
