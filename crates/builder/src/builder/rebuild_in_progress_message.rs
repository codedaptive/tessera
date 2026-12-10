//! `REBUILD_IN_PROGRESS_MESSAGE` (4fdda779 fences.ts:36-37).

/// The CLI's own refusal for a root whose rebuild lock is taken: the builder answers a `seedWorktree`, `init` or
/// `removeIndex` with it when another process is rebuilding that root.
pub const REBUILD_IN_PROGRESS_MESSAGE: &str = "Another index rebuild is already in progress.";
