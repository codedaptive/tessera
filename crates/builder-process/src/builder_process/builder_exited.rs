//! `builder_exited`: the client's state once its builder is gone.

use std::time::Instant;

use super::client_state::ClientState;
use super::schedule_restart::schedule_restart;
use super::BuilderClientTimings;
use ::watch_sync::WatchSyncError;

/// The fork's `onExit` for the child of `generation`; false (nothing changed) when that is not the current child,
/// whose exit was already handled. The builder is down; the freshness it pushed is stale (the next one pushes its
/// own); every request still waiting fails with "the index builder exited"; and, unless the client stops, the next
/// builder is scheduled (`schedule_restart`, the run's length deciding the backoff).
pub(super) fn builder_exited(state: &mut ClientState, generation: u64, now: Instant, timings: &BuilderClientTimings) -> bool {
    let Some(child) = state.child.take_if(|child| child.generation == generation) else {
        return false;
    };
    state.up = false;
    state.fresh.clear();
    for answer in state.pending.values_mut().filter(|answer| answer.is_none()) {
        *answer = Some(Err(WatchSyncError::Failed("the index builder exited".into())));
    }
    schedule_restart(state, Some(now.saturating_duration_since(child.started_at)), now, timings);
    true
}
