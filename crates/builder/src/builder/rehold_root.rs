//! `rehold_root`: open a root again after `close_held_root`, and let go of what that took.

use std::path::Path;
use std::time::Duration;

use super::ensure_root::ensure_root;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::registry::{project_layer_of, ProjectKind};
use crate::JobKind;
use ::host_lock::writer::release_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;

/// How long a wait sleeps between rechecks when nothing is announced (every change is announced).
const RECHECK: Duration = Duration::from_secs(1);

/// Opens `root` again after `close_held_root`, which left it in `building` with `writer.pid` and `rebuild.pid` this
/// process's. A root with an overlay layer, or with an index file, gets a new hold whose `open` job is queued while the
/// root stays in `building` (no other hold of it can start meanwhile; `hold_root` would refuse it), waited for with no
/// deadline until it leaves `Opening`, goes away, or the service stops; then the root leaves `building` and
/// `rebuild.pid` is freed. An index layer whose index was dropped leaves `building`, frees `writer.pid`, and is
/// ensured (`ensure_root`), which queues its cold build: that build takes `rebuild.pid` on this process's own record
/// and frees it at its end; when the answer is not `building`, `rebuild.pid` is freed here. A failed queue of the open
/// is logged, and the root leaves `building` with `rebuild.pid` freed.
pub(super) fn rehold_root(shared: &ServiceShared, root: &Path) {
    let key = root_key(root);
    let overlay = project_layer_of(&shared.options.state_dir, root).is_some_and(|l| l.kind == ProjectKind::Overlay);
    if !overlay && !database_path(root).is_file() {
        shared.lock().building.remove(&key);
        shared.notify();
        release_writer_lock(root, WRITER_LOCK_FILE);
        if !matches!(ensure_root(shared, &key), EnsureOutcome::Building { .. }) {
            release_writer_lock(root, REBUILD_LOCK_FILE);
        }
        return;
    }
    let mut state = shared.lock();
    let generation = state.next_generation;
    state.next_generation += 1;
    match state.queue.enqueue(JobKind::Open, &key, &[]) {
        Ok(_) => {
            state.holds.insert(key.clone(), Hold::opening(generation));
            shared.notify();
            while !state.stopping
                && state.holds.get(&key).is_some_and(|h| h.generation == generation && h.phase == HoldPhase::Opening)
            {
                state = shared.wait(state, RECHECK);
            }
        }
        Err(e) => shared.log(&format!("could not queue the open of {key}: {e}")),
    }
    state.building.remove(&key);
    drop(state);
    shared.notify();
    release_writer_lock(root, REBUILD_LOCK_FILE);
}
