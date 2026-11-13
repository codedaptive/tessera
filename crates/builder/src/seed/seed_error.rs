//! `SeedError`: why seeding a worktree from a sibling's index failed.

use std::path::PathBuf;

/// The ways `seed_from_sibling` fails (the fork's `seedFromSibling` throws, seed.ts:632-770). A failed seed leaves
/// the target as it found it, apart from files other processes put there meanwhile and a `.gitignore` it keeps while
/// another process holds the target's writer lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The source worktree (this path) has no index file to copy.
    NoSourceIndex(PathBuf),
    /// The target worktree (this path) already has an index, or gained one while the seed ran.
    TargetTaken(PathBuf),
    /// Another process held the target worktree's (this path's) writer lock past the retries.
    TargetLocked(PathBuf),
    /// The source could not be fenced for a clean copy: its writer lock was held, or its WAL was not empty.
    SourceBusy(String),
    /// A file operation failed; the message says which.
    Io(String),
    /// The store failed to open or write a database; the store's message.
    Store(String),
}
