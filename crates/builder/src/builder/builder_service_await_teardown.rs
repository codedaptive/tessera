//! `BuilderService::await_teardown`: the test-support wait for the end of the teardown `stop` started (S-100).
//! `stop` returns at its bound while the teardown may go on (4fdda779 service.ts:197-206); a test that must see the
//! holds released and the threads joined waits here instead of on a clock.
#![cfg(any(test, feature = "test-support"))]

use std::time::{Duration, Instant};

use super::BuilderService;

impl BuilderService {
    /// Waits until the teardown thread of the effective `stop` has done its work, joins it, and returns how many
    /// service threads it joined: 2 (the runner and the poller) when the runner had ended within stop's grace, 1
    /// when stop left the runner running. `None` at once before any effective stop, and `None` when `limit`, a hang
    /// guard only, passes first. Once joined, every later call returns the same count.
    pub fn await_teardown(&self, limit: Duration) -> Option<usize> {
        let deadline = Instant::now() + limit;
        // Held throughout, so concurrent waits join the handle once and later ones read the cached count.
        let mut kept = self.teardown.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(joined) = self.teardown_joined.get() {
            return Some(*joined);
        }
        let mut state = self.shared.lock();
        if !state.stopped {
            return None;
        }
        while !state.teardown_done {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            state = self.shared.wait(state, left);
        }
        drop(state);
        let joined = kept.take()?.join().ok()?;
        Some(*self.teardown_joined.get_or_init(|| joined))
    }
}
