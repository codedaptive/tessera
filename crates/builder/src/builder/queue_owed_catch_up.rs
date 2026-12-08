//! `queue_owed_catch_up`: queue again a hold's first catch-up that failed for good or could not be queued.

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_state::ServiceState;
use crate::JobKind;

/// Queues one catch-up of `key` when its hold owes one (`catch_up_owed`) and can take it: open, owned by this
/// process, held, and the service not stopping; the debt is cleared once the job is queued. Does nothing otherwise.
/// The caller announces the change (`notify`) so the runner sees the job. Returns a line to log when the catch-up
/// could not be queued; the hold then still owes it.
pub(super) fn queue_owed_catch_up(state: &mut ServiceState, key: &HoldKey) -> Option<String> {
    let owed = state.holds.get(key).is_some_and(|hold| {
        hold.catch_up_owed && !hold.closed && hold.owner && hold.phase == HoldPhase::Held
    });
    if !owed || state.stopping {
        return None;
    }
    if let Err(e) = state.queue.enqueue(JobKind::CatchUp, &key.root, key.folder.as_deref(), &[]) {
        return Some(format!("could not queue the catch-up of {}: {e}", key.root));
    }
    if let Some(hold) = state.holds.get_mut(key) {
        hold.catch_up_owed = false;
    }
    None
}
