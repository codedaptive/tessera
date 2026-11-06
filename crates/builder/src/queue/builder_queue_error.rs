//! `BuilderQueueError`: why a builder queue call failed.

use std::path::PathBuf;

/// The ways the builder queue fails. Each Kit failure carries the Kit's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuilderQueueError {
    /// The queue is closed to new jobs and retries.
    Stopping,
    /// Another live builder holds the queue's drain lease, or this process already holds the queue. A builder
    /// that died holds the lease until its heartbeat is older than `BUILDER_LEASE_TTL`.
    Busy { path: PathBuf },
    /// The queue file's path is not valid UTF-8, which PersistenceKit needs.
    InvalidPath { path: PathBuf },
    /// PersistenceKit or QueueKit failed to open, read or write the queue file.
    Kit(String),
    /// `complete` or `fail` named a job that is not the one running.
    NotRunning { id: String },
}
