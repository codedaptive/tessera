//! `BuilderQueueError`: why a builder queue call failed.

use std::path::PathBuf;

/// The ways the builder queue fails. Each Kit failure carries the Kit's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuilderQueueError {
    /// Another live builder holds the queue's drain lease. A builder that died without letting go holds it until
    /// its heartbeat is older than the Kit's TTL (`queuekit::DRAIN_LEASE_TTL_SECS`, 15 s).
    Busy { path: PathBuf },
    /// The queue file's path is not valid UTF-8, which PersistenceKit needs.
    InvalidPath { path: PathBuf },
    /// PersistenceKit or QueueKit failed to open, read or write the queue file.
    Kit(String),
    /// `complete` or `fail` named a job that is not the one running.
    NotRunning { id: String },
}
