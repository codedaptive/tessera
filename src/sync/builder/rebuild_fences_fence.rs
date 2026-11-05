//! Take a rebuild lease immediately (4fdda779 fences.ts:129-145).

use std::collections::HashSet;
use std::path::Path;

use super::rebuild_fences::RebuildFences;
use super::rebuild_lease::RebuildLease;
use super::root_key::root_key;
use super::{FenceKind, REBUILD_IN_PROGRESS_MESSAGE};
use crate::server::writer::{is_rebuild_in_progress, read_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE};
use crate::sync::{JobKind, QueuedJob};

impl RebuildFences {
    /// A same-pid leftover is adopted, except when a running cold build owns it.
    pub(crate) fn fence(&mut self, root: &str, kind: FenceKind, running: Option<&QueuedJob>) -> Result<(), String> {
        let path = Path::new(root);
        let key = root_key(path);
        if self.leases.contains_key(&key) || is_rebuild_in_progress(path) {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.into());
        }
        if read_writer_lock(path, REBUILD_LOCK_FILE).is_some_and(|lock| lock.pid == std::process::id())
            && running.is_some_and(|job| job.kind == JobKind::ColdBuild && root_key(Path::new(&job.root)) == key)
        {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.into());
        }
        if matches!(try_acquire_writer_lock(path, "rebuild", REBUILD_LOCK_FILE).map_err(|error| error.to_string())?, WriterAcquire::Taken { .. }) {
            return Err(REBUILD_IN_PROGRESS_MESSAGE.into());
        }
        let serial = self.next_serial;
        self.next_serial += 1;
        self.leases.insert(key.clone(), RebuildLease {
            key, root: root.to_string(), kind, serial, ending: false, released: false,
            holds_writer: false, jobs: HashSet::new(),
        });
        Ok(())
    }
}
