//! `QueuedJob`: one job of the builder queue, as it waits, runs and is written into the queue file.

use serde::{Deserialize, Serialize};

use super::JobKind;

/// A job and what it needs to run. Everything but `id` is the job's payload in the queue file (JSON), so a
/// restarted builder reads back the same job; `id` is the queue file's own id for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedJob {
    /// The job's id in the queue file: 32 lowercase hex characters.
    #[serde(skip)]
    pub id: String,
    pub kind: JobKind,
    /// The project root the job works on.
    pub root: String,
    /// Other canonical roots the job reads or opens (4fdda779 queue.ts:56-61, 109).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_roots: Vec<String>,
    /// The paths a `WatchSync` syncs, relative to `root`; empty for every other kind.
    #[serde(default)]
    pub paths: Vec<String>,
    /// How many times the job has been retried: 0 for a job as it was enqueued.
    #[serde(default)]
    pub attempt: u32,
    /// The queue clock's milliseconds before which the job is not leased (a retry's backoff); 0 for none.
    #[serde(default)]
    pub not_before_ms: u64,
}
