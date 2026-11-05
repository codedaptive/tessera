//! `QueueState`: what the builder queue holds, for a status call.

use super::QueuedJob;

/// The job running now and the jobs waiting in class order (SYNC, COLD, MAINTENANCE), first in first out inside
/// each; a retry still in its backoff is listed where its class puts it, though leasing skips it until ready.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueState {
    pub running: Option<QueuedJob>,
    pub waiting: Vec<QueuedJob>,
}
