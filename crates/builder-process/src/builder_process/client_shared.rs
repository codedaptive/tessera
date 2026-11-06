//! `ClientShared`: what the builder client's threads share.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use super::client_state::ClientState;
use super::BuilderClientOptions;

/// The options, the state behind one lock, and one condition every change is announced on (a child started or
/// exited, `ready`, a reply, a stop), which every waiter rechecks its own condition after.
pub(super) struct ClientShared {
    pub(super) options: BuilderClientOptions,
    pub(super) state: Mutex<ClientState>,
    pub(super) changed: Condvar,
}

impl ClientShared {
    pub(super) fn new(options: BuilderClientOptions) -> ClientShared {
        let state = ClientState::new(options.timings.restart_min);
        ClientShared { options, state: Mutex::new(state), changed: Condvar::new() }
    }

    /// The state, whatever a panicked holder of the lock left in it.
    pub(super) fn lock(&self) -> MutexGuard<'_, ClientState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Releases the lock until the next change or `timeout`, and takes it again.
    pub(super) fn wait<'a>(&self, guard: MutexGuard<'a, ClientState>, timeout: Duration) -> MutexGuard<'a, ClientState> {
        self.changed.wait_timeout(guard, timeout).unwrap_or_else(|e| e.into_inner()).0
    }

    /// Announces a change to every waiter.
    pub(super) fn notify(&self) {
        self.changed.notify_all();
    }

    /// One diagnostic line.
    pub(super) fn log(&self, line: &str) {
        (self.options.log)(line);
    }
}
