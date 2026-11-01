//! `run_job`: run one job by its kind.

use std::sync::Arc;

use super::cold_build_job::cold_build_job;
use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::open_job::open_job;
use super::service_shared::ServiceShared;
use super::sync_job::sync_job;
use crate::sync::{JobKind, QueuedJob, WatchSyncError};

/// The body of each kind that exists: a root's writable open (`open_job`), a cold build (`cold_build_job`), a
/// caller's sync, a catch-up and a watcher's sync (`sync_job`). The kinds of later features (a seed copy, an index
/// recovery, a teardown, a housekeeping pass) fail as not available yet, so a job one of them queued, or a previous
/// builder left, is finished and logged rather than kept.
pub(super) fn run_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    match job.kind {
        JobKind::Open => open_job(shared, &job.root).map(|()| None),
        JobKind::ColdBuild => cold_build_job(shared, &job.root).map(|()| None),
        JobKind::Sync | JobKind::CatchUp | JobKind::WatchSync => sync_job(shared, job).map(Some),
        JobKind::Seed | JobKind::Recover | JobKind::Teardown | JobKind::Housekeeping => {
            Err(WatchSyncError::Failed(format!("{} jobs are not available yet", kind_name(job.kind))))
        }
    }
}
