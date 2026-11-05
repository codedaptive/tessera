//! `open_job`: the body of a root's `open` job.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use super::hold_phase::HoldPhase;
use super::open_index_writer::open_index_writer;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use crate::server::writer::{release_writer_lock, try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
use crate::store::location::database_path;
use crate::sync::{classify_store_error, JobKind, WatchSyncError};

/// The fork's `openWritable` and what follows it: take `writer.pid` of `root` with mode `builder`, open the index
/// for writing with the service's `store_busy_timeout` (the store's open runs its migrations), start the watcher
/// (`start_hold_watch`) and queue the catch-up (neither is kept once the service is stopping). Nothing is done for
/// a hold released while the job waited. When another live process owns `writer.pid` the hold serves nothing and is
/// tried again after `own_retry` (`poll_tick`); that is not a failure. Fails, with `writer.pid` let go, when the
/// root has no index or it cannot be opened (another connection holding SQLite's lock past the busy timeout too).
pub(super) fn open_job(shared: &Arc<ServiceShared>, root: &str) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = root_key(path);
    let generation = match shared.lock().holds.get(&key) {
        Some(hold) if !hold.closed && hold.phase == HoldPhase::Opening => hold.generation,
        _ => return Ok(()),
    };
    if !database_path(path).is_file() {
        return failed(shared, &key, generation, format!("{root} has no index"));
    }
    match try_acquire_writer_lock(path, "builder", WRITER_LOCK_FILE) {
        Err(e) => return failed(shared, &key, generation, format!("could not take the writer lock of {root}: {e}")),
        Ok(WriterAcquire::Taken { .. }) => {
            let next_try = Instant::now() + shared.options.timing.own_retry;
            if let Some(hold) = shared.lock().hold_mut(&key, generation) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
            shared.notify();
            return Ok(());
        }
        Ok(WriterAcquire::Acquired { .. }) => {}
    }
    let store = match open_index_writer(&database_path(path), shared.options.timing.store_busy_timeout) {
        Ok(store) => Arc::new(store),
        Err(e) => {
            release_writer_lock(path, WRITER_LOCK_FILE);
            let error = classify_store_error(&e);
            return failed(shared, &key, generation, error.message().to_string());
        }
    };
    let mut watch = start_hold_watch(shared, path, &key, generation, &store).map(Arc::new);
    let mut state = shared.lock();
    let stopping = state.stopping;
    let open = state.hold_mut(&key, generation).is_some_and(|hold| !hold.closed) && !stopping;
    let queued = if open { state.queue.enqueue(JobKind::CatchUp, &key, &[]).map(|_| ()) } else { Ok(()) };
    // A release waits for this job before it tears the hold down, so the hold is still there to take what it opened.
    // A stopping service has already taken its holds' watchers out, so this one is not installed but stopped here.
    if let Some(hold) = state.hold_mut(&key, generation) {
        hold.owner = true;
        hold.store = Some(store);
        hold.watch = if stopping { None } else { watch.take() };
        hold.phase = HoldPhase::Held;
        hold.caught_up = !open || queued.is_err();
    }
    drop(state);
    shared.notify();
    if let Some(unused) = watch {
        stop_watch(shared, unused);
    }
    if let Err(e) = queued {
        shared.log(&format!("could not queue the catch-up of {root}: {e}"));
    }
    Ok(())
}

/// Calls the diagnostic log without the state lock before publishing the failed open, so a `hold_root` caller
/// that observes this hold's failed phase does so after the log callback returns. Records the failure if the
/// generation still exists, notifies waiters, and fails the job with it.
fn failed(shared: &ServiceShared, key: &str, generation: u64, message: String) -> Result<(), WatchSyncError> {
    shared.log(&format!("Could not hold {key}: {message}"));
    if let Some(hold) = shared.lock().hold_mut(key, generation) {
        hold.phase = HoldPhase::Failed(message.clone());
    }
    shared.notify();
    Err(WatchSyncError::Failed(message))
}
