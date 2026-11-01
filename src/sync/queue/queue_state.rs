//! `QueueState`: what the builder queue holds, for a status call.

use super::QueuedJob;

/// The job running now and the jobs waiting, in the order they would be leased (SYNC class first, then COLD,
/// first in first out inside each; a retry still in its backoff is listed where its class puts it).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueState {
    pub running: Option<QueuedJob>,
    pub waiting: Vec<QueuedJob>,
}
