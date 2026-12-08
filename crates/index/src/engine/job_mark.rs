//! `JobMark`: a sync's incomplete mark, set once, whether it is set, and whether the sync finishes a job cut short.

use ::store::{IndexCompletion, Store, StoreError};

/// The incomplete mark of a sync that owns its job (server spec rule 56), and whether this sync set it: an owned
/// sync finishes its job exactly when it is set (`finish_sync`). The sync's entry point opens it (`sync_repo` before
/// healing the segment vocabulary and zero-node rows, `sync_paths` after routing, before its vocabulary heal) and
/// hands it to `run_sync`. It is set
/// (`Store::begin_index_job`, stamped `at`) at most once, by the first of:
/// - `open`, when the index is not `IndexCompletion::Complete` (cut short, or never finished): the sync finishes
///   that work, so it owns the mark even when it writes no row, and `resumes` says so;
/// - `mark`, called with whether a row write is about to follow, the first time it is called with `true`.
///
/// Setting the mark writes nothing else: the recorded commit and dirty set stay as the last finished job left them
/// until the sync's finishing write replaces them (`finish_sync`), so a sync cut short leaves the mark and the last
/// finished revision.
///
/// A sync that writes no row on a complete index sets none and finishes nothing. With `job_step` (the sync is one
/// step of its caller's job, `IndexOptions::job_step`) it is never set: the caller's job owns the mark. A write
/// error is returned; a failed `begin_index_job` is tried again by a later `mark`.
pub(super) struct JobMark<'a> {
    store: &'a Store,
    at: i64,
    job_step: bool,
    set: bool,
    resumes: bool,
}

impl<'a> JobMark<'a> {
    /// The mark of a sync starting now; reads the index's completion unless `job_step`, and returns its error.
    pub(super) fn open(store: &'a Store, at: i64, job_step: bool) -> Result<Self, StoreError> {
        let resumes = !job_step && store.completion()? != IndexCompletion::Complete;
        let mut mark = JobMark { store, at, job_step, set: false, resumes };
        mark.mark(resumes)?;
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

    /// Whether `open` found the index not complete: the sync finishes a job cut short (or never finished), so the
    /// commit and dirty set it records are not a finished state's.
    pub(super) fn resumes(&self) -> bool {
        self.resumes
    }
}
