//! `remove_gone_step`: the maintenance window's remove-gone step, the builder's housekeeping pass (fork 4fdda779
//! teardown.ts `runHousekeepingPass`).

use super::super::hold_key::HoldKey;
use super::super::hold_phase::HoldPhase;
use super::super::release_every_hold::release_every_hold;
use super::super::release_hold::release_hold;
use super::super::service_shared::ServiceShared;
use super::release_vanished_roots::release_vanished_roots;
use super::StepOutcome;
use crate::registry::sweep_worktrees;
use ::shared::git::default_vcs;

/// The fork's `runHousekeepingPass` for the index builder: `sweep_worktrees` over the service's registry, releasing
/// each root it tears down from this builder's own holds in every folder (`release_every_hold`; the machine server
/// lets go of its own handles), then `release_vanished_roots` over the holds the builder has open, by root and folder
/// (`release_hold` of each vanished one): holds `Held` and not closed, owned or not. A hold still opening (a cold build queued for a root with no index yet) is not let go. Never fails: `Done`
/// with both counts, and each teardown failure, logged and appended after `; kept for the next pass: `, leaves its
/// root for the next window.
pub(super) fn remove_gone_step(shared: &ServiceShared) -> StepOutcome {
    let report = sweep_worktrees(&shared.options.state_dir, &default_vcs(), &|root| {
        release_every_hold(shared, root);
        Ok(())
    });
    for failure in &report.failures {
        shared.log(failure);
    }
    let held: Vec<HoldKey> = shared
        .lock()
        .holds
        .iter()
        .filter(|(_, hold)| hold.phase == HoldPhase::Held && !hold.closed)
        .map(|(key, _)| key.clone())
        .collect();
    let released = release_vanished_roots(&held, &|key| {
        release_hold(shared, key, true);
    });
    let mut message =
        format!("tore down {} gone roots, released {} vanished held roots", report.torn.len(), released.len());
    if !report.failures.is_empty() {
        message.push_str(&format!("; kept for the next pass: {}", report.failures.join("; ")));
    }
    StepOutcome::Done(message)
}
