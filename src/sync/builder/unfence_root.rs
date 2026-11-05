//! End a root's lease without preempting its jobs (4fdda779 fences.ts:155-192).

use std::path::Path;
use std::time::Duration;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

// Recheck on the same fallback cadence as release_root; state changes normally wake the waiter.
const RECHECK: Duration = Duration::from_secs(1);

/// Mark ending now, then release locks when this lease's jobs settle. A later lease is never touched.
pub(super) fn unfence_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    let Some(lease) = state.fences.leases.get_mut(&key) else { return };
    lease.ending = true;
    let serial = lease.serial;
    shared.notify();
    loop {
        let ServiceState { fences, queue, .. } = &mut *state;
        let Some(lease) = fences.leases.get_mut(&key).filter(|lease| lease.serial == serial && !lease.released) else { return };
        if lease.is_idle(queue) {
            fences.drop_locks(&key, serial);
            shared.notify();
            return;
        }
        state = shared.wait(state, RECHECK);
    }
}
