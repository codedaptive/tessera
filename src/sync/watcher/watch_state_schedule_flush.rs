//! `WatchState::schedule_flush`: (re)arm the debounce after an event.

use std::time::Instant;

use super::debounce_delay::debounce_delay;
use super::watch_state::WatchState;

impl WatchState {
    /// Moves the emission to `debounce_delay` after `now`: each event pushes it back (trailing edge), so a burst is
    /// emitted once, after it goes quiet.
    pub(super) fn schedule_flush(&mut self, now: Instant) {
        self.flush_at = Some(now + debounce_delay(self.pending.paths.len(), self.debounce));
    }
}
