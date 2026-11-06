//! `supervise`: start the next builder when its restart is due.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;

/// How long the supervisor sleeps with nothing scheduled: every change is announced, so this only bounds a missed
/// wake-up.
const IDLE_RECHECK: Duration = Duration::from_secs(1);

/// The restart timer of the fork's client, as a thread: while no builder runs and a restart is scheduled, waits until
/// it is due and starts the builder (`spawn_builder`); returns once the client stops.
pub(super) fn supervise(shared: Arc<ClientShared>) {
    let mut state = shared.lock();
    loop {
        if state.stopping {
            return;
        }
        let wait = match state.restart_at {
            Some(at) if state.child.is_none() => {
                let now = Instant::now();
                if now >= at {
                    state.restart_at = None;
                    spawn_builder(&shared, &mut state);
                    drop(state);
                    shared.notify();
                    state = shared.lock();
                    continue;
                }
                at - now
            }
            _ => IDLE_RECHECK,
        };
        state = shared.wait(state, wait);
    }
}
