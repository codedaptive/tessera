//! `release_hold`: let go of a root's hold, freeing `writer.pid` or keeping it (what `release_root` and `close_held_root` call).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::stop_watch::stop_watch;
use crate::folder::release_writer_lock_in;
use ::host_lock::writer::WRITER_LOCK_FILE;

/// How long a wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Drops the hold `key` (one root's index in one folder; the root's holds in other folders are left as they are) and
/// returns after: marks it closed (its queued jobs then refuse to run, and its watcher's waits end), waits out a job
/// running on the root in that folder or naming the root in its `also_roots` in that folder (an open that started finishes
/// first, so what it took is what is let go; one still queued opens nothing; a seed reading the root's index as its
/// source keeps the store it was given open until it ends), stops the watcher (`stop_watch`), closes the search
/// sidecar's writer and the index, and frees that folder's `writer.pid` when `free_writer` and it was this process's; without
/// `free_writer` the hold's `writer.pid` stays this process's. The index is closed here when no other handle to it is
/// left, which is the case once the watcher and the running job are done; a handle still alive is logged, and the
/// index closes when it goes. The hold leaves the map last, so a new hold of the root waits for all of it.
///
/// Returns whether the index is closed: true when it was closed here or the root had no hold or no open index; false
/// when another handle keeps it open, or when another release of the root was already under way (it is waited out,
/// and what it frees is that release's to decide).
pub(super) fn release_hold(shared: &ServiceShared, key: &HoldKey, free_writer: bool) -> bool {
    let mut state = shared.lock();
    let generation = match state.holds.get_mut(key) {
        None => return true,
        Some(hold) if hold.closed => {
            let generation = hold.generation;
            while state.hold_mut(key, generation).is_some() {
                state = shared.wait(state, RECHECK);
            }
            return false;
        }
        Some(hold) => {
            hold.closed = true;
            hold.generation
        }
    };
    shared.notify();
    let busy = |job: &crate::QueuedJob| {
        job.folder == key.folder && (job.root == key.root || job.also_roots.contains(&key.root))
    };
    while state.queue.state().running.is_some_and(|job| busy(&job)) {
        state = shared.wait(state, RECHECK);
    }
    let Some(hold) = state.hold_mut(key, generation) else { return true };
    let (watch, store, owner) = (hold.watch.take(), hold.store.take(), std::mem::replace(&mut hold.owner, false));
    let search = hold.search.take();
    drop(state);
    if let Some(watch) = watch {
        stop_watch(shared, watch);
    }
    drop(search);
    let closed = match store.map(Arc::try_unwrap) {
        Some(Ok(store)) => {
            if let Err(e) = store.close() {
                shared.log(&format!("closing the index of {}: {e}", key.root));
            }
            true
        }
        Some(Err(_)) => {
            shared.log(&format!("the index of {} is still open elsewhere; it closes when that ends", key.root));
            false
        }
        None => true,
    };
    if owner && free_writer {
        release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE);
    }
    let mut state = shared.lock();
    if state.hold_mut(key, generation).is_some() {
        state.holds.remove(key);
    }
    drop(state);
    shared.notify();
    closed
}
