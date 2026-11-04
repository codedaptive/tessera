//! Admit an owner or join its pending answer before applying zero-budget and worker-cap rejection.

use std::path::Path;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::measurement_pending::{Answer, MeasurementPending};
use super::measurement_registry::MeasurementRegistry;
use super::measurement_root::measurement_root;
use super::measurement_stop::MeasurementStop;

pub(super) enum Admission {
    Unknown,
    Joined(Arc<MeasurementPending>),
    Owner {
        pending: Arc<MeasurementPending>,
        receive: Receiver<Answer>,
        start: Instant,
        wall: Instant,
    },
}

pub(super) fn measurement_admission(
    registry: &'static MeasurementRegistry,
    root: &Path,
    database: &Path,
    timeout: Duration,
    clock: &(dyn Fn() -> Instant + Sync),
    work: impl FnOnce(&SyncSender<Answer>, &MeasurementStop) -> Answer + Send + 'static,
) -> Admission {
    let Ok(root) = measurement_root(root) else {
        return Admission::Unknown;
    };
    let Ok(mut state) = registry.state.try_lock() else {
        return Admission::Unknown;
    };
    if state.ending {
        return Admission::Unknown;
    }
    if let Some((_, pending)) = state.pending.iter().find(|(key, _)| *key == root) {
        #[cfg(test)]
        pending
            .waiters
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        return Admission::Joined(pending.clone());
    }
    let wall = Instant::now();
    let start = clock();
    if timeout.is_zero() {
        return Admission::Unknown;
    }
    while let Some(index) = state
        .live
        .iter()
        .position(|(_, handle)| handle.as_ref().is_some_and(|h| h.is_finished()))
    {
        if let Some(handle) = state.live.swap_remove(index).1 {
            let _ = handle.join();
        }
    }
    // Timed-out workers still occupy the fork's two slots until their native calls and final delivery exit.
    if state.live.len() >= 2 {
        return Admission::Unknown;
    }
    let pending = Arc::new(MeasurementPending::new(database.to_path_buf()));
    let worker_pending = pending.clone();
    let (send, receive) = mpsc::sync_channel(0);
    let Ok(handle) = std::thread::Builder::new()
        .name("index-freshness".into())
        .spawn(move || {
            let stop = &worker_pending.stop;
            if stop.requested() {
                return;
            }
            let answer = work(&send, stop);
            if !stop.requested() {
                let _ = send.send(answer);
            }
        })
    else {
        return Admission::Unknown;
    };
    state.pending.push((root, pending.clone()));
    state.live.push((pending.clone(), Some(handle)));
    Admission::Owner {
        pending,
        receive,
        start,
        wall,
    }
}
