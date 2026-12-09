//! `BuilderTimings`: the waits and periods of the builder service.

use std::time::Duration;

/// The fork's holder timings (`HolderDeps`), each its own field so a test can shorten it. `Default` gives the
/// builder's real settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderTimings {
    /// How long an `ensure` waits for its root's `open` job, which queues behind a running job (a cold build runs for
    /// minutes and is never preempted), before it answers and leaves the open queued.
    pub open_wait: Duration,
    /// How long a hold waits for its index recovery job before the open answers anyway. Tessera's store has no
    /// deferred recovery, so no hold queues one yet: the field is the fork's, kept for when it does.
    pub recover_wait: Duration,
    /// How often a hold whose `writer.pid` another live process owns tries to take it.
    pub own_retry: Duration,
    /// How often the held roots' watcher state is read for `freshness` pushes.
    pub poll: Duration,
    /// How long a write waits for SQLite's lock before failing as busy, for the writer opened for a hold and its
    /// sync batches (`Store::open_writer_with_busy_timeout`); cold builds use their own 30 s (`run_cold_build`).
    pub store_busy_timeout: Duration,
}
