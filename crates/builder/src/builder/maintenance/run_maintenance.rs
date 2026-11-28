//! `run_maintenance`: queue one window and collect its per-job results.

use super::super::await_job::await_job;
use super::super::hold_phase::HoldPhase;
use super::super::kind_name::kind_name;
use super::super::service_shared::ServiceShared;
use super::release_registrations::release_registrations;
use super::{MaintenanceReport, MaintenanceStep, StepOutcome};
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use crate::MAINTENANCE_ROOT;

/// Queues all steps under one lock, registering every job before the runner can finish it. Syncs and cold builds
/// can pass any waiting step. A step's failure goes in the report; a stop or enqueue failure ends the request and
/// releases every remaining registration. Only live, owned, held roots receive truncate jobs; the set is the roots
/// this builder holds, not a registry-wide one. Remove-gone and pins are not ported (`maintenance_job.rs`).
pub(in crate::builder) fn run_maintenance(shared: &ServiceShared) -> Result<MaintenanceReport, WatchSyncError> {
    let mut state = shared.lock();
    if state.stopping {
        return Err(WatchSyncError::Failed("the index builder is stopping".into()));
    }
    let mut roots: Vec<String> = state
        .holds
        .iter()
        .filter(|(_, hold)| hold.phase == HoldPhase::Held && hold.owner && !hold.closed)
        .map(|(key, _)| key.clone())
        .collect();
    roots.sort();
    let mut plan = vec![(JobKind::MaintainCleanUp, None)];
    plan.extend(roots.iter().map(|root| (JobKind::MaintainTruncateWal, Some(root.clone()))));
    plan.extend([
        (JobKind::MaintainRemoveGone, None),
        (JobKind::MaintainPins, None),
        (JobKind::MaintainKitRelease, None),
    ]);
    let mut ids = Vec::new();
    for (kind, root) in &plan {
        match state.queue.enqueue(*kind, root.as_deref().unwrap_or(MAINTENANCE_ROOT), &[]) {
            Ok(id) => {
                *state.waiters.entry(id.clone()).or_default() += 1;
                ids.push(id);
            }
            Err(error) => {
                release_registrations(&mut state, &ids);
                // Enqueue can fail after writing, so even a partial window may have work to run.
                shared.notify();
                return Err(WatchSyncError::Failed(format!("could not queue the maintenance window: {error}")));
            }
        }
    }
    shared.notify();
    let mut steps = Vec::new();
    for (index, ((kind, root), id)) in plan.into_iter().zip(&ids).enumerate() {
        let (next, outcome) = await_job(shared, state, id, &|_| None);
        state = next;
        // The extra registration keeps the step until it is copied, including when later jobs finish first.
        let step = state
            .maintenance
            .get(id)
            .filter(|_| state.outcomes.contains_key(id))
            .cloned()
            .ok_or_else(|| {
                outcome.err().unwrap_or_else(|| {
                    WatchSyncError::Failed("the maintenance job gave no step outcome".into())
                })
            });
        release_registrations(&mut state, &ids[index..=index]);
        match step {
            Ok(outcome) => steps.push(MaintenanceStep { step: kind_name(kind), root, outcome }),
            Err(error) => {
                release_registrations(&mut state, &ids[index + 1..]);
                return Err(error);
            }
        }
    }
    if roots.is_empty() {
        steps.insert(1, MaintenanceStep {
            step: kind_name(JobKind::MaintainTruncateWal),
            root: None,
            outcome: StepOutcome::Done("no index is held by the builder".into()),
        });
    }
    Ok(MaintenanceReport { steps })
}
