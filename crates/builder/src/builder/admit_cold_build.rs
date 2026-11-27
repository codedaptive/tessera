//! `admit_cold_build`: whether a cold build may write `.codegraph/` into a root, a worktree root or a plain
//! directory (the fork's `admitColdBuild`, 4fdda779 worktree-lifecycle/seed.ts:781-811).

use std::path::Path;

use super::cold_build_refusal::ColdBuildRefusal;
use super::service_home::service_home;
use ::shared::git::canonical_path;
use ::shared::sensitive_path::{unsafe_index_root_reason, validate_project_path_with_home};

/// `Ok(())` when a cold build may write `.codegraph/` into `root`, else why it may not (`ColdBuildRefusal`, its `git`
/// set only for a plain root now inside git), checked in the fork's order: `root` must still resolve to itself (a key
/// is canonical when it is queued, so a root swapped for a link since then names another directory); a `plain` root
/// (a directory with no git at or above it when queued) must still have none; it must not be an unsafe index root
/// (the filesystem root, the home directory or a parent of it); and it must be an existing directory that is not
/// sensitive. The home is `service_home` over `env`. Reads the filesystem, never writes it.
pub(super) fn admit_cold_build(
    root: &Path,
    plain: bool,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<(), ColdBuildRefusal> {
    let refused = |reason: String| ColdBuildRefusal { git: false, reason };
    let real = canonical_path(root);
    if real != root {
        let (root, real) = (root.display(), real.display());
        return Err(refused(format!("{root} now resolves to {real}, not {root} as when the build was approved")));
    }
    // The fork's `gitRootByStat`: a `.git` entry in the root or any parent. server-core's `git_root_by_stat` does the
    // same, but builder has no dependency on server-core.
    if plain && root.ancestors().any(|dir| dir.join(".git").exists()) {
        let reason = format!("{} is now inside a git repository", root.display());
        return Err(ColdBuildRefusal { git: true, reason });
    }
    let home = service_home(env);
    if let Some(reason) = unsafe_index_root_reason(root, home.as_deref()) {
        return Err(refused(reason.to_string()));
    }
    validate_project_path_with_home(root, home.as_deref()).map_or(Ok(()), |reason| Err(refused(reason)))
}
