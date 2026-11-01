//! `StateLock`: this process's claim on a machine state folder as its one builder.

use std::path::PathBuf;

use crate::server::lockfile::LockSnapshot;

/// The lock's name in the state folder. It is the fork's `builder.pid` (who the builder is and whose server it
/// serves), made a lock: created exclusively, so one builder runs per state folder.
pub(super) const BUILDER_LOCK_FILE: &str = "builder.pid";

/// `builder.pid` as this process created it: the path, and the snapshot it was created as, so dropping the lock
/// removes it only while it is still that file (see `take_state_lock`).
#[derive(Debug)]
pub(super) struct StateLock {
    pub(super) path: PathBuf,
    pub(super) mine: Option<LockSnapshot>,
}
