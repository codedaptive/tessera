//! `RebuildFences::drop_locks` (4fdda779 fences.ts:194-210).

use std::path::Path;

use super::RebuildFences;
use ::host_lock::writer::REBUILD_LOCK_FILE;

impl RebuildFences {
    /// Releases the `rebuild.pid` of the lease of `key` with `serial` and drops its record, once. A later lease of
    /// the same root has another serial and is left alone. The release is best effort, as `release_writer_lock` is.
    pub(super) fn drop_locks(&mut self, key: &str, serial: u64) {
        let Some(lease) = self.leases.get_mut(key).filter(|lease| lease.serial == serial && !lease.released) else {
            return;
        };
        lease.released = true;
        (self.release)(Path::new(&lease.root), REBUILD_LOCK_FILE);
        self.leases.remove(key);
    }
}
