//! `BuilderQueue::open`: take the machine's builder queue.

use std::path::Path;
use std::sync::Arc;

use queuekit::QueueCheckpointStore;

use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use super::prune_done::prune_done;
use super::{BuilderQueue, BuilderQueueError, QueueClock, BUILDER_QUEUE_FILENAME};

impl BuilderQueue {
    /// Open (or create) the queue file in `state_dir` and take its drain lease (QueueKit's heartbeat lease, held
    /// until the queue is dropped). Then, as QueueKit documents for a freshly taken lease: every row a builder
    /// before this one had claimed (the jobs it had waiting, and the one it was running when it died) is put back
    /// and claimed again, so those jobs wait here in the order they were written. Finished rows are dropped
    /// first (`prune_done`). `BuilderQueueError::Busy` when another live builder holds the lease.
    pub fn open(state_dir: &Path, clock: Arc<dyn QueueClock>) -> Result<BuilderQueue, BuilderQueueError> {
        let path = state_dir.join(BUILDER_QUEUE_FILENAME);
        let (kit, storage) = open_kit(&path)?;
        let kit_error = |err: queuekit::QueueError| BuilderQueueError::Kit(err.to_string());
        let lease = QueueCheckpointStore::new(&kit)
            .and_then(|store| store.acquire_drain_lease(&builder_stream()))
            .map_err(kit_error)?
            .ok_or_else(|| BuilderQueueError::Busy { path: path.clone() })?;
        prune_done(storage.as_ref())?;
        drop(storage);
        kit.backend()
            .reclaim_in_flight_for_stream(&builder_stream())
            .map_err(kit_error)?;
        let mut queue = BuilderQueue {
            kit,
            path,
            clock,
            waiting: Vec::new(),
            running: None,
            running_cancelled: false,
            last_stamp: (0, 0),
            _lease: lease,
        };
        queue.intake()?;
        Ok(queue)
    }
}
