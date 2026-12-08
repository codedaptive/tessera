//! `rearm_watch`: bring a held root's watcher back after lock contention.

use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;

/// Calls `WatchSync::rearm_after_lock_contention` on the watcher of the hold of `root`'s index in `folder`: the fork's re-arm when a
/// caller next uses the graph, here when a tool call reaches the builder (an `ensure` or a `caughtUp`). The watcher's
/// own 30 s cooldown keeps many calls from hammering a long-lived writer. The re-arm starts a watcher, which can take
/// a while on a large tree, so it runs with the service's lock released, on a handle of its own, which it lets go
/// before it announces. Logs the re-arm. Nothing for a root not held, released, or without a watcher.
pub(super) fn rearm_watch(shared: &ServiceShared, root: &Path, folder: Option<&str>) {
    let key = HoldKey::of(root, folder);
    let watch = {
        let state = shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed && !state.stopping).and_then(|hold| hold.watch.clone())
    };
    let Some(watch) = watch else { return };
    let rearmed = watch.rearm_after_lock_contention();
    drop(watch);
    shared.notify();
    if rearmed {
        shared.log(&format!("Re-armed file watcher for {}; full catch-up pending.", key.root));
    }
}
