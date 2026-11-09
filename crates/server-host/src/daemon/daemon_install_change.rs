//! `Daemon::install_change`.

use super::Daemon;

impl Daemon {
    /// The first install-change reason recorded by a check, or None until one finds a change.
    pub fn install_change(&self) -> Option<String> {
        self.install_change
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}
