//! `close_held_root`: hold a root, then close its index while keeping its locks, so its index can be dropped.

use std::path::Path;

use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::rehold_root::rehold_root;
use super::release_hold::release_hold;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;

/// The writer-lock mode of the `rebuild.pid` this call takes.
const REGISTER_LOCK_MODE: &str = "register";

/// Holds `root` (`hold_root`, asked again while it answers `Opening`, with no deadline, until the service stops), then
/// closes its index with `writer.pid` kept: the hold must be this process's to write (`Held`, owner, not being
/// released). Takes `rebuild.pid` (so no other process's reader opens the root), puts the root in `building` (so this
/// builder's `ensure` answers `building` and no hold of it starts), and lets go of the hold without freeing
/// `writer.pid` (`release_hold`). On `Ok` the root's index is closed in this builder, and `writer.pid` and
/// `rebuild.pid` name this process; the caller drops the index and then calls `rehold_root`.
///
/// "the index of <root> is in use" (with a failed open's message after it) when the root is rebuilding, failed to
/// open, is another process's to write, its hold went away, the service is stopping, or another process holds
/// `rebuild.pid`: nothing is taken. When the index stays open elsewhere after the release, or `writer.pid` is no longer
/// this process's (a `release` of the root came meanwhile), the index is never dropped: the root is held again
/// (`rehold_root`) and the same error returned.
pub(super) fn close_held_root(shared: &ServiceShared, root: &Path) -> Result<(), String> {
    let key = root_key(root);
    let in_use = |detail: &str| format!("the index of {key} is in use{detail}");
    let mut answer = hold_root(shared, root);
    while answer == HoldResult::Opening && !shared.lock().stopping {
        answer = hold_root(shared, root);
    }
    if let HoldResult::Failed(message) = answer {
        return Err(in_use(&format!(": {message}")));
    }
    if !own_hold(&shared.lock(), &key) {
        return Err(in_use(""));
    }
    if !matches!(try_acquire_writer_lock(root, REGISTER_LOCK_MODE, REBUILD_LOCK_FILE), Ok(WriterAcquire::Acquired { .. })) {
        return Err(in_use(""));
    }
    {
        let mut state = shared.lock();
        if !own_hold(&state, &key) {
            drop(state);
            release_writer_lock(root, REBUILD_LOCK_FILE);
            return Err(in_use(""));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    let writer_ours = || read_writer_lock(root, WRITER_LOCK_FILE).is_some_and(|w| w.pid == std::process::id());
    if !release_hold(shared, &key, false) || !writer_ours() {
        rehold_root(shared, root);
        return Err(in_use(""));
    }
    Ok(())
}

/// Whether the hold of `key` is this process's to write and not being released, with the service not stopping.
fn own_hold(state: &ServiceState, key: &str) -> bool {
    !state.stopping
        && state.holds.get(key).is_some_and(|hold| hold.phase == HoldPhase::Held && hold.owner && !hold.closed)
}
