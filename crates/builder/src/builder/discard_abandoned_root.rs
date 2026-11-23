//! `discard_abandoned_root`: discard a root's abandoned index while nothing of this builder can be writing it.

use std::path::Path;
use std::sync::MutexGuard;

use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::seed::discard_abandoned_index;
use ::store::location::database_path;

/// Discards the abandoned index of `root` (`discard_abandoned_index`, with `RebuildFences::rebuild_held` as its
/// rebuild check). When the index is gone it answers the service lock, still held, so the caller queues the seed or
/// cold build that replaces the index before anyone else sees the root. `None`, with nothing touched, when this
/// builder holds `root` (`holds`) or has its seed, cold build or another discard under way (`building`); `None`
/// too whenever `discard_abandoned_index` refuses, the lock then released. A discard that removed an index logs one
/// line, before the lock is taken again.
///
/// Under the service lock, the checks pass and `root`'s key goes into `building` and `discarding` as markers before
/// the discard touches anything; the discard itself (a SQLite open with a busy wait, a folder removal) runs with no
/// lock held. The markers are removed under the lock taken again after it. On success that lock is the one
/// answered and the announcement is made under it, so a waiter woken by the announcement (`seedWorktree` waiting on
/// `building`) runs only once the caller has dropped that lock, after it queued its job and put the key back in
/// `building` (unless the queue refused the job). Meanwhile `ensure`
/// answers `building` and no hold or open of `root` can start: a hold is only made under the lock, and `hold_root`
/// refuses a key in `building`, so an `open_job` (which takes `writer.pid` under the same lock) exists only for a
/// hold made before the marker, which the `holds` check refuses. That check is needed because
/// `try_acquire_writer_lock` answers Acquired for this process's own record, so the discard cannot see this
/// builder's own hold by its lock files alone. For the same reason a `fence` of `root` would be granted on the
/// discard's own `rebuild.pid`, which the discard then releases: the fence waits while the key is in `discarding`
/// (`handle_request`), so it lands after the discard.
pub(super) fn discard_abandoned_root<'a>(
    shared: &'a ServiceShared,
    root: &Path,
) -> Option<MutexGuard<'a, ServiceState>> {
    let key = root_key(root);
    {
        let mut state = shared.lock();
        if state.holds.contains_key(&key) || state.building.contains(&key) {
            return None;
        }
        state.building.insert(key.clone());
        state.discarding.insert(key.clone());
    }
    let had_index = database_path(root).exists();
    let discarded = discard_abandoned_index(root, &|r| shared.lock().fences.rebuild_held(r));
    if discarded && had_index {
        shared.log(&format!("Discarded the unfinished index of {} (its build was killed).", root.display()));
    }
    let mut state = shared.lock();
    state.building.remove(&key);
    state.discarding.remove(&key);
    if discarded {
        shared.notify();
        return Some(state);
    }
    drop(state);
    shared.notify();
    None
}
