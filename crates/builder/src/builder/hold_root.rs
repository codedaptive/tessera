//! `hold_root`: hold a root that has an index (the fork's `HolderSet.hold`).

use std::path::Path;
use std::time::Instant;

use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::service_shared::ServiceShared;
use crate::folder::is_rebuild_in_progress_in;
use crate::JobKind;

/// Holds `root`'s index in `folder` (its `HoldKey`; None: the default folder): queues its `open` job (`open_job`:
/// `writer.pid`, the writable open, the watcher, the catch-up) and waits at most `open_wait` for it, since it queues
/// behind whatever job runs and a cold build is never preempted. A root already held answers as soon as its open has run; one being released is waited out first, so the new
/// hold never takes `writer.pid` for the old one's teardown to free. A root with no hold that a rebuild holds
/// (`is_rebuild_in_progress_in`: another live process's `rebuild.pid` in that folder) answers `Rebuilding`
/// with no open queued, as does one in `building` (its seed, its cold build, the discard of its abandoned index, or
/// its close for a registration, is under way here; the marker lasts until `rehold_root` releases it or its cold
/// build ends): checked under the lock the hold is made under, so no open of it starts meanwhile. See `HoldResult`
/// for the answers.
pub(super) fn hold_root(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> HoldResult {
    let key = HoldKey::of(root, folder);
    let deadline = Instant::now() + shared.options.timing.open_wait;
    let mut state = shared.lock();
    let generation = loop {
        match state.holds.get(&key) {
            Some(hold) if hold.closed => {}
            Some(hold) if matches!(hold.phase, HoldPhase::Failed(_)) => {
                state.holds.remove(&key);
                continue;
            }
            Some(hold) => break hold.generation,
            None => {
                if is_rebuild_in_progress_in(root, key.folder.as_deref()) || state.building.contains(&key) {
                    return HoldResult::Rebuilding;
                }
                let generation = state.next_generation;
                state.next_generation += 1;
                if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
                    return HoldResult::Failed(e.to_string());
                }
                state.holds.insert(key.clone(), Hold::opening(generation));
                shared.notify();
                break generation;
            }
        }
        let now = Instant::now();
        if now >= deadline || state.stopping {
            return HoldResult::Opening;
        }
        state = shared.wait(state, deadline - now);
    };
    loop {
        match state.holds.get(&key).filter(|hold| hold.generation == generation).map(|hold| &hold.phase) {
            // Released while it opened: the fork's open answers `held` for a hold it finds closed.
            None => return HoldResult::Held,
            Some(HoldPhase::Opening) => {}
            Some(HoldPhase::Failed(error)) => return HoldResult::Failed(error.clone()),
            Some(HoldPhase::Held | HoldPhase::Foreign { .. }) => return HoldResult::Held,
        }
        let now = Instant::now();
        if now >= deadline || state.stopping {
            return HoldResult::Opening;
        }
        state = shared.wait(state, deadline - now);
    }
}
