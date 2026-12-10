//! `BuilderService::seed_worktree_in`: an explicit seed of a worktree from a sibling worktree, in this process, in one
//! index folder.

use std::path::Path;

use super::seed_worktree::seed_worktree;
use super::{BuilderService, SeedOutcome};

impl BuilderService {
    /// Seeds the worktree `project_path` is in from its nearest sibling worktree indexed in `folder` (None: the default
    /// folder; source and target are both that folder's, SPEC rule 39) on this service's job runner and answers how
    /// that went, as a `seedWorktree` request does (see `seed_worktree`): for a caller with the service in its own
    /// process. Blocks until the seed, cold build or discard already under way for the root in that folder has ended;
    /// if a discard's caller queued a seed or cold build for it, it also waits for that job, then answers. It never
    /// queues a cold build. As for every job this service runs, the caller holds the state folder's `builder.pid`
    /// (`BuilderService::start`); a process with no builder running uses `BuilderClient::seed_worktree_in`, whose builder
    /// process takes it.
    pub fn seed_worktree_in(&self, project_path: &Path, folder: Option<&str>) -> SeedOutcome {
        seed_worktree(&self.shared, project_path, folder)
    }
}
