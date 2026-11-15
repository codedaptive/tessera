//! `seed_or_build`: whether an `ensure` of a worktree with no index seeds it from a sibling (the fork's
//! `seedOrBuild`, worktree-lifecycle/seed.ts:1044-1107, its seed half).

use std::path::{Path, PathBuf};

use super::process_env::process_env;
use super::seed_or_build_with::seed_or_build_with;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::seed::sibling_indexes;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance, GitVcs};

/// Seeds the git worktree `path` is in from its nearest indexed sibling worktree, as a `Seed` job, and answers for
/// it; `None` when seeding does not apply (switched off, no sibling to copy, the copy-in path refused), so the
/// caller goes on to the cold build. The seed is waited for at most the open wait. One that finishes within it
/// answers `ready` once the worktree is held (there is no `seeded` kind: the fork's server reads `seeded` as `ready`,
/// client.ts:471), or `building` when a rebuild holds it; one still queued or running when the wait ends answers
/// `building`, as does a worktree whose seed or cold build is already under way. A seed that failed answers `none`,
/// naming the worktree unless another process gave it an index meanwhile (seed.ts:1080, 1091); the seed job logs
/// the failure, not this wait. With a sibling to copy, a cold build is never queued (seed.ts:1084-1090), and no
/// failed build is recorded, so the next call tries the copy again.
pub(super) fn seed_or_build(shared: &ServiceShared, path: &Path) -> Option<EnsureOutcome> {
    seed_or_build_with(shared, path, &process_env, &|path| nearest_source(shared, path))
}

/// The worktree `path` is in and the sibling worktree nearest it by commits with an index that may be seeded from.
/// The git calls are slow, so no service lock is held across them: each fence check takes it on its own.
fn nearest_source(shared: &ServiceShared, path: &Path) -> Option<(PathBuf, PathBuf)> {
    let vcs = GitVcs::default();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|root| shared.lock().fences.rebuild_held(root));
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}
