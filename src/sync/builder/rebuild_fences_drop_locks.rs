//! Release one lease's locks exactly once (4fdda779 fences.ts:195-210).

use std::path::Path;

use super::rebuild_fences::RebuildFences;
use crate::server::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

impl RebuildFences {
    /// The serial prevents an older unfence from releasing a later lease of the same root.
    pub(super) fn drop_locks(&mut self, key: &str, serial: u64) {
        let Some(lease) = self.leases.get_mut(key).filter(|lease| lease.serial == serial && !lease.released) else { return };
        lease.released = true;
        if lease.writer() {
            (self.release)(Path::new(&lease.root), WRITER_LOCK_FILE);
        }
        (self.release)(Path::new(&lease.root), REBUILD_LOCK_FILE);
        let key = lease.key.clone();
        self.leases.remove(&key);
    }
}
