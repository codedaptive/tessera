//! `GitCommitDistance`'s `CommitDistance` impl.

use super::{CommitDistance, GitCommitDistance};
use crate::server::git::nearest_existing_directory;
use crate::sync::GitAnswer;

impl CommitDistance for GitCommitDistance<'_> {
    /// Takes object ids only (hex, as `git worktree list` reports HEADs), so no argument can reach git as an option
    /// or a revision expression.
    fn distance(&self, a: &str, b: &str) -> Option<u64> {
        if !is_object_id(a) || !is_object_id(b) {
            return None;
        }
        let cwd = nearest_existing_directory(&self.dir)?;
        let range = format!("{a}...{b}");
        let GitAnswer::Ok(out) = self.git.run(&cwd, &["rev-list", "--count", &range]) else {
            return None;
        };
        if out.is_empty() || !out.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        out.parse().ok()
    }
}

/// A full or abbreviated git object id: 4 to 64 hex digits (SHA-1 is 40, SHA-256 is 64).
fn is_object_id(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit())
}
