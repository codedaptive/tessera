//! `GitHookName::as_str`: the hook's file name.

use super::GitHookName;

impl GitHookName {
    /// The hook's file name in the hooks folder.
    pub fn as_str(self) -> &'static str {
        match self {
            GitHookName::PostCommit => "post-commit",
            GitHookName::PostMerge => "post-merge",
            GitHookName::PostCheckout => "post-checkout",
        }
    }
}
