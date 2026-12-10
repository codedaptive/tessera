//! `seed_or_build`: whether an `ensure` of a worktree with no index, or with its own abandoned index, seeds it from a
//! sibling (the fork's `seedOrBuild`, `4fdda779 seed.ts:1044-1092`, its seed half).

use std::path::Path;

use super::nearest_source::nearest_source;
use super::seed_or_build_with::seed_or_build_with;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;

/// Seeds the git worktree `path` is in from its nearest sibling worktree indexed in `folder` (None: the default
/// folder; the seed's source and target are both that folder's), as a `Seed` job, and answers for
/// it; `None` when seeding does not apply (no sibling to copy, the copy-in path refused), so the caller goes on to
/// the cold build. A path whose nearest folder at or above it with a layer record has an overlay record is held
/// instead, whatever siblings exist: its open builds the overlay (`seed_or_build_with`). With `replace_abandoned`,
/// the worktree's abandoned index is discarded right before the seed is queued (`seed_or_build_with`). The seed is
/// waited for at most the open wait. One that finishes within it answers `ready` once the worktree is held (there is
/// no `seeded` kind: the fork's server reads `seeded` as `ready`, client.ts:471), or `building` when a rebuild
/// holds it; one still queued or running when the wait ends answers `building`, as does a worktree whose seed or
/// cold build is already under way. A seed that failed answers `none`, naming the worktree unless another process
/// gave it an index meanwhile (seed.ts:1080, 1091); the seed job logs the failure, not this wait. With a sibling to
/// copy, a cold build is never queued (seed.ts:1084-1090), and no failed build is recorded, so the next call tries
/// the copy again.
pub(super) fn seed_or_build(
    shared: &ServiceShared,
    path: &Path,
    folder: Option<&str>,
    replace_abandoned: bool,
) -> Option<EnsureOutcome> {
    seed_or_build_with(shared, path, folder, replace_abandoned, &|path| nearest_source(path, folder))
}
