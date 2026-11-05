//! Release fences after a bounded stop (4fdda779 fences.ts:173-182).

use super::rebuild_fences::RebuildFences;

impl RebuildFences {
    /// Release even leases with jobs still running: stop has already given the queue its grace.
    pub(crate) fn release_all(&mut self) {
        let leases: Vec<_> = self.leases.values_mut().map(|lease| {
            lease.ending = true;
            (lease.key.clone(), lease.serial)
        }).collect();
        for (key, serial) in leases {
            self.drop_locks(&key, serial);
        }
    }
}
