//! How long a change to one record waits for its lock (fork 4fdda779 project-registry.ts:146-155).

use std::time::Duration;

/// How long registering, pinning, unpinning or unregistering a root waits for the record lock: a live holder can be
/// descheduled for seconds under load, and teardown holds the lock across a git call bounded at 5 s and a recursive
/// index deletion (fork :146-155).
pub(super) const LOCK_WAIT: Duration = Duration::from_secs(30);
