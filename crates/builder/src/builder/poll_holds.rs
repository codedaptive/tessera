//! `poll_holds`: the poll thread: freshness pushes, and the retry of roots another process owns.

use std::sync::Arc;
use std::time::Instant;

use super::poll_tick::poll_tick;
use super::service_shared::ServiceShared;
use super::{BuilderPush, BuilderToServer};

/// Every `poll` until `stop`, one `poll_tick`, its pushes sent as `freshness` with the lock released, each naming its
/// hold's folder (None, left off the line, for the default folder). The watcher
/// has no event for "the pending set changed", so its state is polled, as in the fork.
pub(super) fn poll_holds(shared: Arc<ServiceShared>) {
    let poll = shared.options.timing.poll;
    loop {
        let now = Instant::now();
        for (state, folder) in poll_tick(&shared, now) {
            (shared.options.send)(&BuilderToServer::Push(BuilderPush::Freshness { state, folder }));
        }
        let next_tick = now + poll;
        let mut state = shared.lock();
        while !state.stopping && Instant::now() < next_tick {
            state = shared.wait(state, next_tick.saturating_duration_since(Instant::now()));
        }
        if state.stopping {
            return;
        }
    }
}
