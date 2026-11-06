//! `package_target`: a package-relative target as a project-relative path.

use crate::paths::escapes_root;
use crate::paths::join_path;

/// `./src/index.ts` inside package `dir` as a project-relative path; `None` for an empty target, one that leaves the
/// package (`../x`), or an absolute one.
pub(super) fn package_target(dir: &str, target: &str) -> Option<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return None;
    }
    let inside = join_path("", trimmed);
    if escapes_root(&inside) {
        return None;
    }
    Some(join_path(dir, trimmed))
}
