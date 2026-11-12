//! `GitVcs`: the `Vcs` of a git working copy.

use super::GitEnvPolicy;

/// The one `Vcs` implementation: each question is one to three bounded git calls (`git_run`) under `policy`, which
/// every call passes on (the worktree hook uses Hook, everything else Lifecycle).
#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}
