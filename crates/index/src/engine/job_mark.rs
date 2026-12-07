//! `JobMark`: a sync's incomplete mark, set once, whether it is set, and a git-state clear owed until it is.

use ::store::{IndexCompletion, Store, StoreError};

use crate::clear_git_index_state;

/// The incomplete mark of a sync that owns its job (server spec rule 56), and whether this sync set it: an owned
/// sync finishes its job exactly when it is set (`finish_sync`). The sync's entry point opens it (`sync_repo` before
/// healing zero-node rows, `sync_paths` after routing) and hands it to `run_sync`. It is set
/// (`Store::begin_index_job`, stamped `at`) at most once, by the first of:
/// - `open`, when the index is not `IndexCompletion::Complete` (cut short, or never finished): the sync finishes
///   that work, so it owns the mark even when it writes no row;
/// - `mark`, called with whether a row write is about to follow, the first time it is called with `true`.
///
/// The git state's clear (`clear_git_index_state`, owed when `GitIndexSnapshot::clear`) changes the recorded
/// revision, so it never comes before the mark: `owe_git_clear` clears at once when the mark is set or the sync is a
/// step of its caller's job, and otherwise remembers it, and `mark` clears right after setting the mark, before the
/// row write that follows. A clear still owed when the sync ends is `finish_sync`'s to fold into its one write.
///
/// A sync that writes no row on a complete index sets none and finishes nothing. With `job_step` (the sync is one
/// step of its caller's job, `IndexOptions::job_step`) it is never set: the caller's job owns the mark. A write
/// error is returned; a failed `begin_index_job` is tried again by a later `mark`.
pub(super) struct JobMark<'a> {
    store: &'a Store,
    at: i64,
    job_step: bool,
    set: bool,
    git_clear_owed: bool,
}

impl<'a> JobMark<'a> {
    /// The mark of a sync starting now; reads the index's completion unless `job_step`, and returns its error.
    pub(super) fn open(store: &'a Store, at: i64, job_step: bool) -> Result<Self, StoreError> {
        let mut mark = JobMark { store, at, job_step, set: false, git_clear_owed: false };
        let owed = !job_step && store.completion()? != IndexCompletion::Complete;
        mark.mark(owed)?;
        Ok(mark)
    }

    /// Sets the mark when `writes` and it is not set yet (never with `job_step`), then performs an owed git clear.
    pub(super) fn mark(&mut self, writes: bool) -> Result<(), StoreError> {
        if self.set || self.job_step || !writes {
            return Ok(());
        }
        self.store.begin_index_job(self.at)?;
        self.set = true;
        if self.git_clear_owed {
            clear_git_index_state(self.store, self.at)?;
            self.git_clear_owed = false;
        }
        Ok(())
    }

    /// Clears the git state now when the mark is set or with `job_step`; otherwise owes it to the next `mark`.
    pub(super) fn owe_git_clear(&mut self) -> Result<(), StoreError> {
        if self.set || self.job_step {
            return clear_git_index_state(self.store, self.at);
        }
        self.git_clear_owed = true;
        Ok(())
    }

    /// Whether this sync set the mark.
    pub(super) fn is_set(&self) -> bool {
        self.set
    }

    /// Whether a git clear is still owed: no mark was set after `owe_git_clear`.
    pub(super) fn git_clear_owed(&self) -> bool {
        self.git_clear_owed
    }
}
