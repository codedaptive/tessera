//! `catch_job_panic`: a job's panic turned into its failure, so the runner lives on.

use std::panic::{catch_unwind, AssertUnwindSafe};

use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::panic_message::panic_message;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

/// What `run` answers for `job`, or, when it panics, a `Failed` naming the job's kind, its root and the panic's
/// message. Unwinding past `run` is safe to assert: the service state it may have touched sits behind a lock whose
/// every taker reads through poisoning (`ServiceShared::lock`).
pub(super) fn catch_job_panic(job: &QueuedJob, run: impl FnOnce() -> JobOutcome) -> JobOutcome {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|payload| {
        Err(WatchSyncError::Failed(format!(
            "the {} job of {} panicked: {}",
            kind_name(job.kind),
            job.root,
            panic_message(payload.as_ref())
        )))
    })
}
