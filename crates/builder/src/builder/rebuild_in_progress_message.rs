//! `REBUILD_IN_PROGRESS_MESSAGE` (4fdda779 fences.ts:36-37).

/// The CLI's own refusal for a root whose rebuild lock is taken, so a `seedWorktree`, `init` or `removeIndex` the
/// builder refuses for another process's rebuild says what an in-process `codegraph index` does.
pub const REBUILD_IN_PROGRESS_MESSAGE: &str = "Another index rebuild is already in progress.";
