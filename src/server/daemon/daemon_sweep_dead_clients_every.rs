//! `Daemon::sweep_dead_clients_every`.

use super::{reap_dead_clients, Daemon};
use crate::server::lockfile::is_process_alive;
use std::sync::atomic::Ordering;
use std::time::Duration;

impl Daemon {
    /// Starts the dead-client sweep, as the fork's liveness sweep: every `every`, drop the clients whose process
    /// or host has died without their connection signalling its close (a host killed outright can leave it
    /// open). The server never exits for being idle, so a phantom client would cost only its session; the
    /// sweep keeps even that bounded. The thread ends at its first look after `stop`.
    pub fn sweep_dead_clients_every(&self, every: Duration) {
        let (clients, stopping) = (self.clients.clone(), self.stopping.clone());
        std::thread::spawn(move || {
            while !stopping.load(Ordering::SeqCst) {
                std::thread::sleep(every);
                reap_dead_clients(&clients, &is_process_alive);
            }
        });
    }
}
