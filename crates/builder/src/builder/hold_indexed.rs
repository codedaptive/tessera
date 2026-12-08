//! `hold_indexed`: the `ensure` answer for a root that has an index (the fork's `BuilderService.holdRoot`,
//! `4fdda779 builder/service.ts:173-177`).

use std::path::Path;

use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::queue_owed_catch_up::queue_owed_catch_up;
use super::rearm_watch::rearm_watch;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;

/// Re-arms the watcher of `root`'s hold in `key`'s folder when lock contention parked it, then holds that index
/// (`hold_root`): a rebuild, or a seed, cold build or discard of it under way here, answers `building` with nothing
/// opened; every other outcome of the hold answers `ready` under `key`'s root. A held root whose first catch-up failed for good has it queued again
/// (`queue_owed_catch_up`).
pub(super) fn hold_indexed(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    rearm_watch(shared, root, folder);
    match hold_root(shared, root, folder) {
        HoldResult::Rebuilding => EnsureOutcome::Building { root: key.root },
        HoldResult::Held => {
            let queued = queue_owed_catch_up(&mut shared.lock(), &HoldKey::of(root, folder));
            shared.notify();
            if let Some(line) = queued {
                shared.log(&line);
            }
            EnsureOutcome::Ready { root: key.root }
        }
        HoldResult::Opening | HoldResult::Failed(_) => EnsureOutcome::Ready { root: key.root },
    }
}
