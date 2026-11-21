//! `ResolverPool`: read-only resolver workers that resolve a batch's chunks side by side.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::ScopedJoinHandle;

use super::pool_batch::PoolBatch;
use super::pool_message::{FromWorker, ToWorker};

/// Two to sixteen worker threads, each with its own store reader and resolver (`store_worker`), living inside the
/// caller's thread scope. `resolve_batch` (or `begin_batch`, then `finish_batch`) fans a batch's chunks out and
/// merges their outputs in chunk order, so the caller writes exactly what one resolver would have given; workers only
/// read. A batch may be begun while an earlier one is unfinished, so the workers go from one batch to the next
/// without waiting for the caller (the driver keeps at most two begun): the workers' slots are shared, the earlier
/// batch's waiting chunks go out first, and each batch is finished in begin order with only its own outputs and
/// ticks. Used from the one thread that owns it. Dropping it closes every inbox and joins every worker, so no worker
/// outlives the pool.
pub(crate) struct ResolverPool<'scope> {
    /// Each worker's inbox, by worker number.
    pub(super) inboxes: Vec<Sender<ToWorker>>,
    /// The outbox every worker sends to. The pool holds no sender of it, so it reports disconnected once every
    /// worker has ended.
    pub(super) outbox: Receiver<FromWorker>,
    /// The worker threads, joined on drop.
    pub(super) handles: Vec<ScopedJoinHandle<'scope, ()>>,
    /// Set by the first failure; from then on the pool refuses every batch.
    pub(super) failed: Cell<bool>,
    /// The number the next begun batch gets.
    pub(super) next_batch: Cell<u64>,
    /// Chunks sent and not yet answered, by worker number, whichever batch they belong to.
    pub(super) in_flight: RefCell<Vec<usize>>,
    /// The begun batches not yet finished, in begin order.
    pub(super) open: RefCell<VecDeque<PoolBatch>>,
}
