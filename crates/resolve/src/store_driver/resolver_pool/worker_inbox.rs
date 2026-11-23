//! `WorkerInbox`: one worker's end of the chunk queue.

use std::sync::Arc;

use super::chunk_queue::ChunkQueue;

/// What a worker body receives from the pool: the shared queue and the worker's number, which picks its forgets.
pub(crate) struct WorkerInbox {
    pub(super) queue: Arc<ChunkQueue>,
    pub(super) worker: usize,
}
