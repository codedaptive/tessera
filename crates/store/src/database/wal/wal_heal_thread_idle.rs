//! The idle worker state for readers and writer opens with no heal to run.

use super::wal_heal_thread::WalHealThread;

impl WalHealThread {
    /// No worker and no report; readers do no WAL maintenance.
    pub(in crate::store::database) fn idle() -> Self {
        Self { thread: None }
    }
}
