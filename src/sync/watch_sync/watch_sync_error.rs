//! `WatchSyncError`: how a watch-driven sync run failed, as the driver tells the two apart.

/// The fork's two failure modes of a watcher's `syncFn`. Each carries the message to log or show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSyncError {
    /// The fork's `LockUnavailableError`: another writer holds the index, so the sync made no progress. Quiet
    /// (never `on_sync_error`), retried with backoff, degraded past `MAX_LOCK_RETRIES`, and the only mode a later
    /// `rearm_after_lock_contention` recovers from.
    LockUnavailable(String),
    /// Any other failure (a store write, a corrupt file, an out-of-memory resolution): reported per attempt
    /// through `on_sync_error`, retried with backoff, degraded past `MAX_SYNC_FAILURE_RETRIES`.
    Failed(String),
}
