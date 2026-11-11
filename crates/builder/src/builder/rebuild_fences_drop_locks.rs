//! `RebuildFences::drop_locks` (4fdda779 fences.ts:194-210).

use std::path::Path;

use super::RebuildFences;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

impl RebuildFences {
    /// Releases the locks of the lease of `key` with `serial` (`writer.pid` first when a lease job took it, then
    /// `rebuild.pid`) and drops its record, once. A later lease of the same root has another serial and is left
    /// alone. The releases are best effort, as `release_writer_lock` is.
    pub(super) fn drop_locks(&mut self, key: &str, serial: u64) {
        let Some(lease) = self.leases.get_mut(key).filter(|lease| lease.serial == serial && !lease.released) else {
            return;
        };
        lease.released = true;
        let root = Path::new(&lease.root);
        if lease.writer() {
            (self.release)(root, WRITER_LOCK_FILE);
        }
        (self.release)(root, REBUILD_LOCK_FILE);
        self.leases.remove(key);
    }
}
