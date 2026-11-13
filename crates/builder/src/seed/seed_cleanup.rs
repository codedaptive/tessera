//! `SeedCleanup`: which of its own files a failed seed removes.

/// What `cleanup_plan` decided. The staged copy and its side files always go; these two are decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedCleanup {
    /// Remove the empty WAL the seed wrote beside the database path.
    pub remove_wal: bool,
    /// Remove the `.gitignore` the seed wrote into the target's data directory.
    pub remove_gitignore: bool,
}
