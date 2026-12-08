//! `hold_indexed`: the `ensure` answer for a root that has an index (the fork's `BuilderService.holdRoot`,
//! `4fdda779 builder/service.ts:173-177`).

use std::path::Path;

use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_owed_catch_up::queue_owed_catch_up;
use super::rearm_watch::rearm_watch;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;

/// Re-arms `root`'s watcher when lock contention parked it, then holds `root` (`hold_root`): a rebuild, or a seed,
/// cold build or discard of `root` under way here, answers `building` with nothing opened; every other outcome of
/// the hold answers `ready` under `key`. A held root whose first catch-up failed for good has it queued again
/// (`queue_owed_catch_up`).
pub(super) fn hold_indexed(shared: &ServiceShared, root: &Path, key: String) -> EnsureOutcome {
    rearm_watch(shared, root);
    match hold_root(shared, root) {
        HoldResult::Rebuilding => EnsureOutcome::Building { root: key },
        HoldResult::Held => {
            let queued = queue_owed_catch_up(&mut shared.lock(), &root_key(root));
            shared.notify();
            if let Some(line) = queued {
                shared.log(&line);
            }
            EnsureOutcome::Ready { root: key }
        }
        HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root: key },
    }
}
