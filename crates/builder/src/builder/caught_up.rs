//! `caught_up`: the `caughtUp` request (the fork's `HolderSet.caughtUp`).

use std::path::Path;
use std::time::Duration;

use super::hold_phase::HoldPhase;
use super::hold_key::HoldKey;
use super::rearm_watch::rearm_watch;
use super::service_shared::ServiceShared;

/// How long the wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Returns once the hold of `root`'s index in `folder` has run its first catch-up ok, or that catch-up failed for good (the hold owes it,
/// and the next `ensure` queues it again: `hold_indexed`), at once when the root is not held, its open failed, another
/// process owns it, or the service stops. It never queues a catch-up itself. A hold whose open waits behind a running
/// job is waited for, as the fork's is. A watcher parked by lock contention is re-armed first.
pub(super) fn caught_up(shared: &ServiceShared, root: &str, folder: Option<&str>) {
    let key = HoldKey::of(Path::new(root), folder);
    rearm_watch(shared, Path::new(root), folder);
    let mut state = shared.lock();
    loop {
        let done = match state.holds.get(&key) {
            None => true,
            Some(hold) => {
                hold.closed || hold.caught_up || hold.catch_up_owed || matches!(hold.phase, HoldPhase::Failed(_))
            }
        };
        if done || state.stopping {
            return;
        }
        state = shared.wait(state, RECHECK);
    }
}
