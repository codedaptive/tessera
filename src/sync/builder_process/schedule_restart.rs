//! `schedule_restart`: when the next builder starts.

use std::time::{Duration, Instant};

use super::client_state::ClientState;
use super::BuilderClientTimings;

/// The fork's `scheduleRestart`: the next builder starts after the current backoff, which then doubles up to
/// `restart_max`. A builder that ran `stable_run` or longer (`ran_for`; `None` for one that never started) puts the
/// backoff back to `restart_min` first. Nothing is scheduled while the client stops or a restart is already set.
pub(super) fn schedule_restart(state: &mut ClientState, ran_for: Option<Duration>, now: Instant, timings: &BuilderClientTimings) {
    if state.stopping || state.restart_at.is_some() {
        return;
    }
    if ran_for.is_some_and(|ran| ran >= timings.stable_run) {
        state.backoff = timings.restart_min;
    }
    let delay = state.backoff;
    state.backoff = (delay * 2).min(timings.restart_max);
    state.restart_at = Some(now + delay);
}
