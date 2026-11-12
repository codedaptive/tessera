//! `BuilderQueue::open`: take the machine's builder queue.

use std::path::Path;
use std::sync::Arc;

use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use super::{BuilderQueue, BuilderQueueError, QueueClock, BUILDER_QUEUE_FILENAME};

impl BuilderQueue {
    /// Open (or create) the queue file in `state_dir` and take its Kit drain lease, heartbeating until drop.
    /// With the lease freshly taken, put every job a builder left claimed back into the queue, in stamp order.
    /// Done rows stay in the file: the Kit has no call to delete them (MOOT-KIT-ISSUES 15(b)).
    /// `BuilderQueueError::Busy` when another live builder holds the lease or this process holds the queue.
    ///
    /// A caller outside `run_builder` must hold the state folder's `builder.pid` while its jobs run: that lock keeps
    /// a second process off even if the 3 s lease lapses. `run_builder` removes it after bounded stop; a surviving
    /// in-process job then has only the drain lease against another process, and the Kit's same-process open guard.
    pub fn open(state_dir: &Path, clock: Arc<dyn QueueClock>) -> Result<BuilderQueue, BuilderQueueError> {
        let path = state_dir.join(BUILDER_QUEUE_FILENAME);
        let kit = open_kit(&path)?;
        let lease = BuilderLease::take(&path)?.ok_or_else(|| BuilderQueueError::Busy { path: path.clone() })?;
        kit.backend()
            .reclaim_in_flight_for_stream(&builder_stream())
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        let mut queue = BuilderQueue {
            kit,
            path,
            clock,
            waiting: Vec::new(),
            running: None,
            running_cancelled: false,
            closed: false,
            last_stamp: (0, 0),
            _lease: lease,
            #[cfg(test)]
            clean_ups: 0,
            #[cfg(test)]
            submits: 0,
            #[cfg(test)]
            fail_submit_at: None,
            #[cfg(test)]
            clean_up_error: None,
            #[cfg(test)]
            released: None,
        };
        queue.intake()?;
        Ok(queue)
    }
}
