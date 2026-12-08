//! `open_job`: the body of a root's `open` job.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use super::hold_phase::HoldPhase;
use super::layer_catch_up::layer_catch_up;
use super::open_index_writer::open_index_writer;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use ::host_lock::writer::is_rebuild_in_progress;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::watch_sync::classify_store_error;
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

/// The fork's `openWritable` and what follows it: take `writer.pid` of `root` with mode `builder`, open its store
/// for writing, start the watcher (`start_hold_watch`) and queue the catch-up (neither is kept once the service is
/// stopping). An index root's store is its index, opened with the service's `store_busy_timeout` (the store's open
/// runs its migrations). A layer root (an overlay layer record, `project_layer_of`) needs no file on disk: its store
/// is the overlay's write handle from `layer_catch_up`, which builds the overlay when it is missing or stale and
/// finishes a build that stopped partway. Nothing is done for a hold released while the job waited. When a rebuild
/// holds the root (`is_rebuild_in_progress`: another live process's `rebuild.pid`, so `writer.pid` is not taken) or
/// another live process owns `writer.pid`, the hold serves nothing and is tried again after `own_retry`
/// (`poll_tick`); that is not a failure.
/// Fails when an index root has no index, or `writer.pid` cannot be taken (neither has taken it), or the store cannot
/// be opened or the layer caught up (another connection holding SQLite's lock past the busy timeout too), with
/// `writer.pid` let go in this last case.
pub(super) fn open_job(shared: &Arc<ServiceShared>, root: &str) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = root_key(path);
    let layer = project_layer_of(&shared.options.state_dir, path).filter(|layer| layer.kind == ProjectKind::Overlay);
    let state = shared.lock();
    let generation = match state.holds.get(&key) {
        Some(hold) if !hold.closed && hold.phase == HoldPhase::Opening => hold.generation,
        _ => return Ok(()),
    };
    if layer.is_none() && !database_path(path).is_file() {
        drop(state);
        return failed(shared, &key, generation, format!("{root} has no index"));
    }
    // `None`: a rebuild holds the root, so `writer.pid` is not taken.
    let writer = if is_rebuild_in_progress(path) {
        Ok(None)
    } else {
        try_acquire_writer_lock(path, "builder", WRITER_LOCK_FILE).map(Some)
    };
    drop(state);
    match writer {
        Err(e) => return failed(shared, &key, generation, format!("could not take the writer lock of {root}: {e}")),
        Ok(None | Some(WriterAcquire::Taken { .. })) => {
            let next_try = Instant::now() + shared.options.timing.own_retry;
            if let Some(hold) = shared.lock().hold_mut(&key, generation) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
            shared.notify();
            return Ok(());
        }
        Ok(Some(WriterAcquire::Acquired { .. })) => {}
    }
    let opened = match &layer {
        Some(layer) => layer_catch_up(shared, path, layer, false).map(|(store, _)| store),
        None => open_index_writer(&database_path(path), shared.options.timing.store_busy_timeout)
            .map_err(|e| classify_store_error(&e)),
    };
    let store = match opened {
        Ok(store) => Arc::new(store),
        Err(error) => {
            release_writer_lock(path, WRITER_LOCK_FILE);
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
        hold.caught_up = !open;
        hold.catch_up_owed = open && queued.is_err();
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

/// Records the failed open on the hold (its `hold_root` caller answers with it), logs it (an open that outlasted
/// the caller's wait has no caller left to tell), and fails the job with it.
fn failed(shared: &ServiceShared, key: &str, generation: u64, message: String) -> Result<(), WatchSyncError> {
    if let Some(hold) = shared.lock().hold_mut(key, generation) {
        hold.phase = HoldPhase::Failed(message.clone());
    }
    shared.notify();
    shared.log(&format!("Could not hold {key}: {message}"));
    Err(WatchSyncError::Failed(message))
}
