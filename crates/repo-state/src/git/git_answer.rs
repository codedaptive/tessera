//! `GitAnswer`: what one git call said.

/// The outcome of one `Git::run`.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitAnswer {
    /// git exited 0; its stdout, trimmed.
    Ok(String),
    /// git ran and exited non-zero (`status` is `None` when a signal ended it); its stderr, as git wrote it.
    Exit { status: Option<i32>, stderr: String },
    /// git could not be asked: not installed, the spawn failed, or it ran past the time bound and was killed.
    Unavailable,
}
