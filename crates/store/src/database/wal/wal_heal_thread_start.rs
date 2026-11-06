//! Start the writer's background heal only when its Kit measurement found an oversized WAL.

use std::path::Path;
use std::thread;

use super::heal_oversized_wal::heal_oversized_wal;
use super::wal_heal_thread::WalHealThread;

impl WalHealThread {
    /// Use the writer's measurement without another read. A failed spawn leaves the next open to retry.
    pub(in crate::store::database) fn start(path: &Path, threshold: u64, wal_bytes: u64) -> Self {
        if wal_bytes <= threshold {
            return Self::idle();
        }
        let path = path.to_path_buf();
        Self {
            thread: thread::Builder::new()
                .name("wal-heal".into())
                .spawn(move || heal_oversized_wal(&path, threshold))
                .ok(),
        }
    }
}
