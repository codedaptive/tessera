//! `FreshOutcome`: what a `--fresh` wait ended with (fork 4fdda779 checkpoint.ts:341-342, waitForFreshTracked's
//! checkpoint fields and `settled`).

use super::fresh_sync_failure::FreshSyncFailure;
use std::sync::mpsc::Receiver;

/// The last pending count (`None` when it could not be measured), the time waited, whether the bound passed,
/// the failed sync's error text, and `settled`: the outcome of a sync still running at the bound, `None` when
/// no sync is.
pub(crate) struct FreshOutcome {
    pub pending: Option<usize>,
    pub waited_ms: u64,
    pub timed_out: bool,
    pub sync_error: Option<String>,
    pub settled: Option<Receiver<Result<(), FreshSyncFailure>>>,
}
