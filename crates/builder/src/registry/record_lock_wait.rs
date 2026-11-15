//! How long a change to one record waits for its lock (fork 4fdda779 project-registry.ts:152-161).

use std::time::Duration;

/// How long registering, pinning, unpinning or unregistering a root waits for the record lock: a live holder can be
/// descheduled for seconds under load, and teardown holds the lock across a git call bounded at 5 s and a recursive
/// index deletion (fork :137-150). The fork waits 2 s (`RECORD_LOCK_WAIT_MS`); this port waits longer for that reason.
pub(super) const LOCK_WAIT: Duration = Duration::from_secs(30);
