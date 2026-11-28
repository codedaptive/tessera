//! `RebuildFences::release_all` (4fdda779 fences.ts:173-182).

use super::RebuildFences;

impl RebuildFences {
    /// Ends every lease and releases its locks without waiting for its jobs: the builder is stopping, its queue
    /// closed and given its grace, so a job still running belongs to a process about to exit.
    pub(crate) fn release_all(&mut self) {
        let leases: Vec<(String, u64)> =
            self.leases.values().map(|lease| (lease.key.clone(), lease.serial)).collect();
        for (key, serial) in leases {
            self.drop_locks(&key, serial);
        }
    }
}
