//! `BuilderClient::stop`: stop the builder for good.

use std::time::Instant;

use super::BuilderClient;
use crate::sync::WatchSyncError;

impl BuilderClient {
    /// The fork's `stop`: nothing restarts any more, the builder's stdin is closed (it exits once its running job
    /// had its grace), and this waits at most the stop wait for it to exit; a builder still in its job after that is
    /// left to end on its own. Every request still waiting fails with "the index builder was stopped", and later ones
    /// answer as failed at once. Idempotent.
    pub fn stop(&self) {
        let shared = &self.shared;
        let mut state = shared.lock();
        state.stopping = true;
        state.restart_at = None;
        let stdin = state.child.as_mut().and_then(|child| child.stdin.take());
        drop(stdin);
        shared.notify();
        let deadline = Instant::now() + shared.options.timings.stop_wait;
        while state.child.is_some() {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            state = shared.wait(state, deadline - now);
        }
        for answer in state.pending.values_mut().filter(|answer| answer.is_none()) {
            *answer = Some(Err(WatchSyncError::Failed("the index builder was stopped".into())));
        }
        drop(state);
        shared.notify();
        let supervisor = self.supervisor.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(handle) = supervisor {
            let _ = handle.join();
        }
    }
}
