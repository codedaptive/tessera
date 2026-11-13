//! `SeedFiles`: where one seed writes in the target, and which of those files it owns.

use std::path::PathBuf;

/// The paths of one seed and the files it wrote, which a failed seed removes and nothing else (seed.ts:686-702).
pub(super) struct SeedFiles {
    /// The target worktree's root.
    pub(super) target: PathBuf,
    /// The source worktree's data directory, where its `.gitignore` is read from.
    pub(super) source_dir: PathBuf,
    /// The target's data directory.
    pub(super) dir: PathBuf,
    /// The target's database path.
    pub(super) db: PathBuf,
    /// The staged copy (`staging_name`) in `dir`.
    pub(super) staged: PathBuf,
    /// The `.gitignore` this seed wrote, as written.
    pub(super) gitignore: Option<super::OwnFile>,
    /// The empty `<db>-wal` this seed wrote, as written.
    pub(super) wal: Option<super::OwnFile>,
    /// Whether the failure cleanup has already run (under the install's lock).
    pub(super) cleaned: bool,
}
