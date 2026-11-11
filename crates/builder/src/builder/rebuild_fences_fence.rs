//! `RebuildFences::fence` (4fdda779 fences.ts:128-145, 212-215).

use std::collections::HashSet;
use std::path::Path;

use super::root_key::root_key;
use super::{FenceKind, RebuildFences, RebuildLease, REBUILD_IN_PROGRESS_MESSAGE};
use crate::{JobKind, QueuedJob};
use ::host_lock::writer::{
    is_rebuild_in_progress, read_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE,
};

impl RebuildFences {
    /// Fences `root` for `kind` by taking its `rebuild.pid`, and records the lease with the next serial. Refused
    /// with `REBUILD_IN_PROGRESS_MESSAGE` when the root is fenced already, another live process holds its
    /// `rebuild.pid`, this pid holds it for a cold build of the root that is `running` now, or the lock is taken.
    /// A `rebuild.pid` naming this pid with no such cold build is a leftover of an earlier lease or cold build and is
    /// adopted. A lock file that cannot be written is refused with its error. Queues nothing.
    pub(crate) fn fence(&mut self, root: &str, kind: FenceKind, running: Option<&QueuedJob>) -> Result<(), String> {
        let path = Path::new(root);
        let key = root_key(path);
        if self.leases.contains_key(&key) || is_rebuild_in_progress(path) {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.to_string());
        }
        // A cold build takes rebuild.pid inside its job under this pid, so only the running job tells a record in
        // use from a leftover; a cold build still queued has taken nothing.
        let own_record = read_writer_lock(path, REBUILD_LOCK_FILE).is_some_and(|lock| lock.pid == std::process::id());
        let cold_build_running = running
            .is_some_and(|job| job.kind == JobKind::ColdBuild && root_key(Path::new(&job.root)) == key);
        if own_record && cold_build_running {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.to_string());
        }
        let taken = try_acquire_writer_lock(path, "rebuild", REBUILD_LOCK_FILE).map_err(|error| error.to_string())?;
        if matches!(taken, WriterAcquire::Taken { .. }) {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.to_string());
        }
        let serial = self.next_serial;
        self.next_serial += 1;
        let lease = RebuildLease {
            key: key.clone(),
            root: root.to_string(),
            kind,
            serial,
            ending: false,
            released: false,
            holds_writer: false,
            jobs: HashSet::new(),
        };
        self.leases.insert(key, lease);
        Ok(())
    }
}
