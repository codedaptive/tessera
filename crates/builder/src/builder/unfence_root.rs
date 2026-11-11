//! `unfence_root`: end a root's lease without preempting its jobs (4fdda779 fences.ts:155-192).

use std::path::Path;
use std::time::Duration;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

/// The recheck under the service's change announcements, which bounds a missed one.
const RECHECK: Duration = Duration::from_secs(1);

/// Marks the lease of `root` ending at once (a lease job that has not started refuses to run) and announces it,
/// waits until the lease's queued and running jobs have left the queue, then releases its locks
/// (`RebuildFences::drop_locks`). Returns at once when `root` has no lease, and without touching a later lease of
/// the root when this one was released meanwhile (`release_all` on stop). Never fails.
pub(super) fn unfence_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    let Some(lease) = state.fences.leases.get_mut(&key) else { return };
    lease.ending = true;
    let serial = lease.serial;
    shared.notify();
    loop {
        let ServiceState { fences, queue, .. } = &mut *state;
        let Some(lease) = fences.leases.get_mut(&key).filter(|lease| lease.serial == serial) else { return };
        if lease.is_idle(queue) {
            fences.drop_locks(&key, serial);
            shared.notify();
            return;
        }
        state = shared.wait(state, RECHECK);
    }
}
