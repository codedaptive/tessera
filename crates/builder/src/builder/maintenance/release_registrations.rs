//! `release_registrations`: release a maintenance window's extra job registrations.

use super::super::service_state::ServiceState;

/// Releases the window's extra registrations, including jobs it has not reached when an exit interrupts the window.
pub(super) fn release_registrations(state: &mut ServiceState, ids: &[String]) {
    for id in ids {
        state.waiters.entry(id.clone()).and_modify(|count| *count -= 1);
        if state.waiters.get(id) == Some(&0) {
            state.waiters.remove(id);
            state.outcomes.remove(id);
            state.maintenance.remove(id);
        }
    }
}
