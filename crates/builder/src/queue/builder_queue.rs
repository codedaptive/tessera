//! `BuilderQueue`: the index builder's job queue on a QueueKit file (SPEC items 9 and 10; the fork's `JobQueue`
//! in `src/extensions/host/builder/queue.ts`, made durable).

use std::path::PathBuf;
use std::sync::Arc;

use queuekit::{PersistenceKitBackend, QueueKit};

use super::builder_lease::BuilderLease;

use super::{QueueClock, QueuedJob};

/// The builder's queue: one job runs at a time; ready SYNC-class jobs precede cold builds, which precede
/// maintenance; first in, first out among ready jobs in each class. A running job is never preempted. A `Sync`
/// asked for while one of the same root waits shares it.
///
/// Every job is a row of the queue file (`BUILDER_QUEUE_FILENAME` in the state dir), so waiting jobs, and the one
/// running, survive the builder: the next builder to open the file runs them. The queue holds QueueKit's drain
/// lease on the file for as long as it lives, so one builder at a time uses it, and it claims every row after
/// it is written (a claim that fails leaves it to the next lease; intake passes `usize::MAX` as the claim's limit, so one claim takes every waiting row, in stamp
/// order; the Kit's claim has no priority order), keeping the order and the waiting list itself. A row is
/// finished when its job completes or fails, is coalesced into a waiting `Sync`, or cannot be read.
pub struct BuilderQueue {
    pub(super) kit: QueueKit<PersistenceKitBackend>,
    pub(super) path: PathBuf,
    pub(super) clock: Arc<dyn QueueClock>,
    /// Claimed jobs not started, in enqueue order.
    pub(super) waiting: Vec<QueuedJob>,
    pub(super) running: Option<QueuedJob>,
    /// Set by `close`: refuse submissions, retries and leases, keeping waiting jobs for the next builder.
    pub(super) closed: bool,
    /// A job row is written to the file and not yet claimed into `waiting` (`write`); the next `intake` (from a
    /// lease, a submit, a `fail` or an open) claims it.
    pub(super) unclaimed: bool,
    /// The stamp of the last job written or read back (`next_stamp`).
    pub(super) last_stamp: (i64, i32),
    /// Released when the queue is dropped: its heartbeat thread stops and releases the Kit lease.
    pub(super) _lease: BuilderLease,
    #[cfg(test)]
    pub(crate) clean_ups: usize,
    /// Test-only: how many jobs `write` has written since the queue was opened.
    #[cfg(test)]
    pub(crate) submits: usize,
    /// Test-only fault hook: once the write whose count (`submits`, from 1) equals this has left its job unclaimed,
    /// the next `intake` returns a `Kit` error instead of claiming it, the error-after-the-write case. It fires
    /// once, so a later claim takes the job.
    #[cfg(test)]
    pub(crate) fail_submit_at: Option<usize>,
    /// Test-only fault hook: when set, `clean_up` returns this error instead of its count.
    #[cfg(test)]
    pub(crate) clean_up_error: Option<super::BuilderQueueError>,
}
