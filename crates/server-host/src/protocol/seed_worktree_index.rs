//! The server's ensure gate in its own folder, for an MCP call and a CLI tool call.

use super::seed_worktree_index_in::seed_worktree_index_in;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use std::path::Path;

/// `seed_worktree_index_in` in the server's own folder (folder key None): None lets the handler run, Some is the
/// note to answer with instead.
pub(super) fn seed_worktree_index(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    cli_index_root: Option<&Path>,
) -> Option<String> {
    seed_worktree_index_in(engine, project_path, anchor, cli_index_root, None)
}
