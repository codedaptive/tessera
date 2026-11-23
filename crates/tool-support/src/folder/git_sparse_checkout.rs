//! `git_sparse_checkout`: whether a git working tree is a sparse checkout.

use std::path::Path;

use ::vcs::{git_output, GitEnvPolicy};

/// Whether the git working tree at `root` (its own `.git` directory, or a linked worktree's `.git` file naming its
/// git directory) has sparse checkout on. The pattern file `<gitdir>/info/sparse-checkout` is looked for first, so
/// a full checkout costs a few stats; only when it exists does one git process read `core.sparseCheckout`, since
/// `git sparse-checkout disable` turns the setting off and leaves the file behind.
pub(crate) fn git_sparse_checkout(root: &Path) -> bool {
    let dot_git = root.join(".git");
    let git_dir = if dot_git.is_dir() {
        dot_git
    } else {
        let Ok(text) = std::fs::read_to_string(&dot_git) else {
            return false;
        };
        let Some(target) = text.trim().strip_prefix("gitdir:") else {
            return false;
        };
        root.join(target.trim())
    };
    git_dir.join("info/sparse-checkout").exists()
        && git_output(
            root,
            &["config", "--bool", "core.sparseCheckout"],
            GitEnvPolicy::Lifecycle,
        )
        .as_deref()
            == Some("true")
}
