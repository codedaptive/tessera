//! `BuilderClient::seed_worktree_in`: seed a worktree's index in a folder from a sibling worktree now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, SeedOutcome};

impl BuilderClient {
    /// Tessera's explicit seed (the fork has no `seedWorktree` request; this one follows `seedOrBuild`'s seed half,
    /// `4fdda779 seed.ts:1044-1092`): sends a `seedWorktree` request for `project_path` in the index folder `folder`
    /// (None: the default folder) and blocks until the builder answers or exits, with no timeout, since a seed copies
    /// a whole index. Never fails: the reply's result when it is a `SeedOutcome`; `Failed` saying the reply was not a
    /// seed outcome when it has no result or another one; and `Failed` with the client's message when the builder is
    /// down past the up wait, exits or is stopped first, or answers with a failure.
    pub fn seed_worktree_in(&self, project_path: &str, folder: Option<&str>) -> SeedOutcome {
        let request = |id| BuilderRequest::SeedWorktree {
            id,
            project_path: project_path.to_string(),
            folder: folder.map(str::to_string),
        };
        match client_rpc(&self.shared, request, None) {
            Ok(result) => result.and_then(|value| serde_json::from_value(value).ok()).unwrap_or_else(|| {
                SeedOutcome::Failed { message: "the index builder's seed reply is not a seed outcome".into() }
            }),
            Err(e) => SeedOutcome::Failed { message: e.message().to_string() },
        }
    }
}
