//! `GitAnswer::stdout`: the answer's output when git succeeded.

use super::GitAnswer;

impl GitAnswer {
    /// The trimmed stdout of a successful, non-empty answer; `None` for a failure or an empty output (git said
    /// nothing a caller could use).
    /// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
    pub fn stdout(&self) -> Option<&str> {
        match self {
            GitAnswer::Ok(out) if !out.is_empty() => Some(out),
            _ => None,
        }
    }
}
