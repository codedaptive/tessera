//! `run_job`: run one job by its kind.

use std::sync::Arc;

use super::cold_build_job::cold_build_job;
use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::maintenance::maintenance_job;
use super::open_job::open_job;
use super::seed_job::seed_job;
use super::service_shared::ServiceShared;
use super::sync_job::sync_job;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

/// The body of each kind that exists: a root's writable open (`open_job`), a cold build (`cold_build_job`), a seed
/// from a sibling's index (`seed_job`), a caller's sync, a catch-up and a watcher's sync (`sync_job`), and individual
/// maintenance steps (`maintenance_job`). Maintenance records completed, failed and unavailable steps by job id.
/// Recovery, teardown and housekeeping fail as not available yet; those jobs are finished and logged rather than kept.
pub(super) fn run_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    match job.kind {
        JobKind::Open => open_job(shared, &job.root, job.folder.as_deref()).map(|()| None),
        JobKind::ColdBuild => cold_build_job(shared, &job.id, &job.root, job.folder.as_deref()).map(|()| None),
        JobKind::Seed => seed_job(shared, job).map(|()| None),
        JobKind::Sync | JobKind::CatchUp | JobKind::WatchSync => sync_job(shared, job).map(Some),
        JobKind::MaintainCleanUp
        | JobKind::MaintainTruncateWal
        | JobKind::MaintainRemoveGone
        | JobKind::MaintainPins
        | JobKind::MaintainKitRelease => maintenance_job(shared, job),
        JobKind::Recover | JobKind::Teardown | JobKind::Housekeeping => {
            Err(WatchSyncError::Failed(format!("{} jobs are not available yet", kind_name(job.kind))))
        }
    }
}
