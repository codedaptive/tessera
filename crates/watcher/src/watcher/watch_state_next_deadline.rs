//! `WatchState::next_deadline`: when the worker next has something to do without an event.

use std::time::Instant;

use super::watch_state::WatchState;

impl WatchState {
    /// The earliest armed emission, tree refresh or gone check; `None` when nothing is armed (the worker then waits
    /// for an event alone).
    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.flush_at.into_iter().chain(self.tree_refresh_at).chain(self.gone_checks.values().copied()).min()
    }
}
