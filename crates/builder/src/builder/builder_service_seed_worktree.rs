//! `BuilderService::seed_worktree`: an explicit seed of a worktree from a sibling worktree, in this process, in the
//! default index folder.

use std::path::Path;

use super::{BuilderService, SeedOutcome};

impl BuilderService {
    /// `seed_worktree_in` of `project_path` in the default index folder.
    pub fn seed_worktree(&self, project_path: &Path) -> SeedOutcome {
        self.seed_worktree_in(project_path, None)
    }
}
