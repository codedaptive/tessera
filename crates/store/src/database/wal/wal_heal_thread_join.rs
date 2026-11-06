//! Join a writer open's optional WAL heal.

use super::wal_heal_report::WalHealReport;
use super::wal_heal_thread::WalHealThread;

impl WalHealThread {
    /// Wait for the worker; an idle worker or a worker panic has no report.
    pub(in crate::store::database) fn join(mut self) -> Option<WalHealReport> {
        self.thread.take()?.join().ok()
    }
}
