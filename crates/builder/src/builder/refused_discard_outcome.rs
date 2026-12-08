//! `refused_discard_outcome`: the `ensure` answer once `discard_abandoned_root` refused a root.

use std::path::Path;

use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::folder::is_rebuild_in_progress_in;
use crate::seed::is_abandoned_index;

/// Judges `root`'s index in `key`'s folder again after it was not discarded as abandoned: `building` while its seed, cold build or another
/// discard is under way here (`building`); else `none` while the index is still judged abandoned, keeping it; else,
/// the index no longer abandoned (a live process or a rebuild took it), it is held (`hold_indexed`). The fork answers
/// `none` for every refusal (`4fdda779 seed.ts:1067, 1104`).
pub(super) fn refused_discard_outcome(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    let folder = key.folder.as_deref();
    if is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    hold_indexed(shared, root, key)
}
