//! `maintenance_job`: run and record one lowest-priority maintenance step.

use std::sync::Arc;

use super::super::job_outcome::JobOutcome;
use super::super::kind_name::kind_name;
use super::super::service_shared::ServiceShared;
use super::truncate_wal_step::truncate_wal_step;
use super::StepOutcome;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

/// Runs a step without the service lock, except for queue cleanup, reading a truncate's hold and recording its
/// per-job outcome.
/// Failure and unavailability also become job failures, so the job log records their reasons.
pub(in crate::builder) fn maintenance_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    let outcome = match job.kind {
        JobKind::MaintainCleanUp => match shared.lock().queue.clean_up() {
            Ok(removed) => StepOutcome::Done(format!("removed {removed} finished rows")),
            Err(error) => StepOutcome::Failed(error.to_string()),
        },
        JobKind::MaintainTruncateWal => truncate_wal_step(shared, &job.root),
        JobKind::MaintainRemoveGone => StepOutcome::NotAvailable(
            "teardown is not ported: the builder has no housekeeping pass (fork 4fdda779 teardown.ts sweepWorktrees, \
             which tears down each registered root that is gone, and releaseVanishedRoots, which releases each held \
             root whose index is gone; docs/lanes/sync.md:23-27)"
                .into(),
        ),
        JobKind::MaintainPins => StepOutcome::NotAvailable(
            "the builder has no pinned-root catch-up step (fork 4fdda779 pinned-open.ts reads listRegisteredProjects \
             with PROJECT_FLAG_PINNED); once ported, a pinned root's catch-up is an ordinary sync job"
                .into(),
        ),
        JobKind::MaintainKitRelease => match (shared.options.kit_releases)() {
            Ok(message) => StepOutcome::Done(message),
            Err(error) => StepOutcome::Failed(error),
        },
        _ => StepOutcome::Failed(format!("{} is not a maintenance job", kind_name(job.kind))),
    };
    shared.lock().maintenance.insert(job.id.clone(), outcome.clone());
    match outcome {
        StepOutcome::Done(_) => Ok(None),
        StepOutcome::Failed(message) => Err(WatchSyncError::Failed(message)),
        StepOutcome::NotAvailable(reason) => Err(WatchSyncError::Failed(format!("not available: {reason}"))),
    }
}
