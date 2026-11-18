//! `ResolverPool`: read-only resolver workers that resolve a batch's chunks side by side.

use std::cell::Cell;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::ScopedJoinHandle;

use super::pool_message::{FromWorker, ToWorker};

/// Two to sixteen worker threads, each with its own store reader and resolver (`store_worker`), living inside the
/// caller's thread scope. `resolve_batch` (or `begin_batch`, then `finish_batch`) fans a batch's chunks out and
/// merges their outputs in chunk order, so the caller writes exactly what one resolver would have given; workers only
/// read. One batch is in flight at a time. Used from the one thread that owns it. Dropping it closes every inbox and
/// joins every worker, so no worker outlives the pool.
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
}
