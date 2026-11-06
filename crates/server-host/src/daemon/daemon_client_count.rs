//! `Daemon::client_count`.

use super::Daemon;

impl Daemon {
    /// How many connections the server is serving now. A connection leaves the count once its client has
    /// closed it and its session has ended.
    pub fn client_count(&self) -> usize {
        self.clients.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
}
