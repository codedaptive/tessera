//! `unfence_root`: end a root's lease without preempting its jobs (4fdda779 fences.ts:155-192).

use std::path::Path;

use super::root_key::root_key;
use super::service_shared::ServiceShared;

/// Releases the locks of the lease of `root` (`RebuildFences::drop_locks`) and announces the change; its jobs are
/// not preempted. Returns at once when `root` has no lease. Never fails.
pub(super) fn unfence_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    let Some(serial) = state.fences.leases.get(&key).map(|lease| lease.serial) else { return };
    shared.notify();
    state.fences.drop_locks(&key, serial);
    shared.notify();
}
