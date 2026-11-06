//! `GitHookName`: the git hooks the sync hook can be installed in.

/// The fork's `GitHookName`: the hooks after which files on disk have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitHookName {
    PostCommit,
    PostMerge,
    PostCheckout,
}
