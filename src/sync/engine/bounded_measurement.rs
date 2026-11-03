//! `bounded_measurement`: return unknown at the status deadline, even inside blocking discovery or a store read.

use std::sync::mpsc::{self, SyncSender};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::PendingChangeCounts;
use crate::store::StoreError;

/// The fork keeps at most two live measurement workers, including those whose caller has timed out. A blocked
/// filesystem or SQLite read must not let repeated status calls create an unbounded number of workers.
const MAX_MEASUREMENTS: usize = 2;

type Answer = Result<Option<PendingChangeCounts>, StoreError>;

/// `work` owns its inputs and connection. `Ok(None)` on `progress` is a checkpoint, `Some(counts)` is the final
/// answer. The zero-capacity channel applies backpressure and tells work to stop when the caller abandons it.
/// Handles retain slots through final delivery and thread exit, not just the work callback's return. Only finished
/// workers are joined; waiting for a reply never holds the registry lock. Contention or poison answers unknown.
/// `clock` permits deterministic deadline tests; wall time also bounds the wait when that clock stands still.
pub(super) fn bounded_measurement(
    workers: &'static Mutex<Vec<JoinHandle<()>>>,
    timeout: Duration,
    clock: &(dyn Fn() -> Instant + Sync),
    work: impl FnOnce(&SyncSender<Answer>) -> Answer + Send + 'static,
) -> Answer {
    let wall_start = Instant::now();
    let start = clock();
    if timeout.is_zero() {
        return Ok(None);
    }
    let Ok(mut workers) = workers.try_lock() else {
        return Ok(None);
    };
    while let Some(finished) = workers.iter().position(JoinHandle::is_finished) {
        let _ = workers.swap_remove(finished).join();
    }
    if workers.len() >= MAX_MEASUREMENTS {
        return Ok(None);
    }
    let (send, receive) = mpsc::sync_channel(0);
    let Ok(worker) = std::thread::Builder::new().name("index-freshness".into()).spawn(move || {
        let _ = send.send(work(&send));
    }) else {
        return Ok(None);
    };
    workers.push(worker);
    drop(workers);
    loop {
        let elapsed = clock().saturating_duration_since(start).max(wall_start.elapsed());
        let Some(left) = timeout.checked_sub(elapsed).filter(|left| !left.is_zero()) else {
            return Ok(None);
        };
        match receive.recv_timeout(left) {
            Ok(Ok(None)) => continue,
            answer => {
                let elapsed = clock().saturating_duration_since(start).max(wall_start.elapsed());
                return if elapsed >= timeout { Ok(None) } else { answer.unwrap_or(Ok(None)) };
            }
        }
    }
}
