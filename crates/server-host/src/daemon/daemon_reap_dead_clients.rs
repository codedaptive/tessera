//! `Daemon::reap_dead_clients`.

use super::{reap_dead_clients, Daemon};

impl Daemon {
    /// Closes and drops every client whose process (or host) is gone, by `is_alive`; returns how many
    /// (`reap_dead_clients` over this server's clients).
    pub fn reap_dead_clients(&self, is_alive: &dyn Fn(u32) -> bool) -> usize {
        reap_dead_clients(&self.clients, is_alive)
    }
}
