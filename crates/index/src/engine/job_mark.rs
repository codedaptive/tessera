//! `JobMark`: a sync's incomplete mark, set once, and whether it is set.

use ::store::{IndexCompletion, Store, StoreError};

/// The incomplete mark of a sync that owns its job (server spec rule 56), and whether this sync set it: an owned
/// sync finishes its job exactly when it is set (`finish_sync`). It is set (`Store::begin_index_job`, stamped `at`)
/// at most once, by the first of:
/// - `open`, when the sync rewrites the git state whole (`full_git`, a whole-tree sync with `IndexOptions::git`):
///   that write clears the recorded commit before any row, so a sync cut short there must read incomplete;
/// - `open`, when the index is not `IndexCompletion::Complete` (cut short, or never finished): the sync finishes
///   that work, so it owns the mark even when it writes no row;
/// - `mark`, called with whether a row commit is about to follow, the first time it is called with `true`.
///
/// A sync that writes nothing on a complete index sets none and finishes nothing, so `Store::revision` stays. With
/// `job_step` (the sync is one step of its caller's job, `IndexOptions::job_step`) it is never set: the caller's job
/// owns the mark. A write error is returned, and a later `mark` tries again.
pub(super) struct JobMark<'a> {
    store: &'a Store,
    at: i64,
    job_step: bool,
    set: bool,
}

impl<'a> JobMark<'a> {
    /// The mark of a sync starting now; reads the index's completion unless `job_step` or `full_git`, and returns its
    /// error.
    pub(super) fn open(store: &'a Store, at: i64, job_step: bool, full_git: bool) -> Result<Self, StoreError> {
        let mut mark = JobMark { store, at, job_step, set: false };
        let owed = !job_step && (full_git || store.completion()? != IndexCompletion::Complete);
        mark.mark(owed)?;
        Ok(mark)
    }

    /// Sets the mark when `writes` and it is not set yet (never with `job_step`).
    pub(super) fn mark(&mut self, writes: bool) -> Result<(), StoreError> {
        if self.set || self.job_step || !writes {
            return Ok(());
        }
        self.store.begin_index_job(self.at)?;
        self.set = true;
        Ok(())
    }

    /// Whether this sync set the mark.
    pub(super) fn is_set(&self) -> bool {
        self.set
    }
}
