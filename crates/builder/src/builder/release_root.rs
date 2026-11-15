//! `release_root`: the `release` request (the fork's `HolderSet.release` and `teardown`).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::stop_watch::stop_watch;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;

/// How long a wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Drops the hold of `root` and returns after, so another process can take the slot: marks it closed (its queued jobs
/// then refuse to run, and its watcher's waits end), waits out a job running on the root or naming it in its
/// `also_roots` (an open that started finishes first, so what it took is what is let go; one still queued opens
/// nothing; a seed reading the root's index as its source keeps the store it was given open until it ends), stops the
/// watcher (`stop_watch`), closes the search sidecar's writer and the index, and frees `writer.pid` when it was this
/// process's. The index is closed here when no other handle to it is left, which is the case once the watcher and the
/// running job are done; a handle still alive is logged, and the index closes when it goes. The hold leaves the map
/// last, so a new hold of the root waits for all of it. A root not held returns at once; one already being released
/// is waited for.
pub(super) fn release_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    let generation = match state.holds.get_mut(&key) {
        None => return,
        Some(hold) if hold.closed => {
            let generation = hold.generation;
            while state.hold_mut(&key, generation).is_some() {
                state = shared.wait(state, RECHECK);
            }
            return;
        }
        Some(hold) => {
            hold.closed = true;
            hold.generation
        }
    };
    shared.notify();
    while state.queue.state().running.is_some_and(|job| job.root == key || job.also_roots.contains(&key)) {
        state = shared.wait(state, RECHECK);
    }
    let Some(hold) = state.hold_mut(&key, generation) else { return };
    let (watch, store, owner) = (hold.watch.take(), hold.store.take(), std::mem::replace(&mut hold.owner, false));
    let search = hold.search.take();
    drop(state);
    if let Some(watch) = watch {
        stop_watch(shared, watch);
    }
    drop(search);
    match store.map(Arc::try_unwrap) {
        Some(Ok(store)) => {
            if let Err(e) = store.close() {
                shared.log(&format!("closing the index of {key}: {e}"));
            }
        }
        Some(Err(_)) => shared.log(&format!("the index of {key} is still open elsewhere; it closes when that ends")),
        None => {}
    }
    if owner {
        release_writer_lock(Path::new(&key), WRITER_LOCK_FILE);
    }
    let mut state = shared.lock();
    if state.hold_mut(&key, generation).is_some() {
        state.holds.remove(&key);
    }
    drop(state);
    shared.notify();
}
