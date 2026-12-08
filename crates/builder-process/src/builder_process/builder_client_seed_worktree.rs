//! `BuilderClient::seed_worktree`: seed a worktree's index from a sibling worktree now, in the default folder.

use super::BuilderClient;
use ::builder::SeedOutcome;

impl BuilderClient {
    /// `seed_worktree_in` in the default index folder.
    pub fn seed_worktree(&self, project_path: &str) -> SeedOutcome {
        self.seed_worktree_in(project_path, None)
    }
}
