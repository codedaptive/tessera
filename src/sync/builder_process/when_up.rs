//! `when_up`: wait for a builder that can take requests.

use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::client_state::ClientState;

/// The fork's `whenUp`: true once the builder has said `ready`; false when the client stops or `wait` passes first.
/// The lock is released while waiting and held again on return.
pub(super) fn when_up<'a>(
    shared: &'a ClientShared,
    mut state: MutexGuard<'a, ClientState>,
    wait: Duration,
) -> (MutexGuard<'a, ClientState>, bool) {
    let deadline = Instant::now() + wait;
    loop {
        if state.up {
            return (state, true);
        }
        let now = Instant::now();
        if state.stopping || now >= deadline {
            return (state, false);
        }
        state = shared.wait(state, deadline - now);
    }
}
