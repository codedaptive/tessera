//! Dropping a store waits for its background WAL heal without propagating a worker panic.

use super::wal_heal_thread::WalHealThread;

impl Drop for WalHealThread {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
