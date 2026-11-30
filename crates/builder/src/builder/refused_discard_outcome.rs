//! `refused_discard_outcome`: the `ensure` answer once `discard_abandoned_root` refused a root.

use std::path::Path;

use super::hold_indexed::hold_indexed;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use crate::seed::is_abandoned_index;
use ::host_lock::writer::is_rebuild_in_progress;

/// Judges `root` again after its abandoned index was not discarded: `building` while its seed, cold build or another
/// discard is under way here (`building`); else `none` while the index is still judged abandoned, keeping it; else,
/// the index no longer abandoned (a live process or a rebuild took it), it is held (`hold_indexed`). The fork answers
/// `none` for every refusal (`4fdda779 seed.ts:1067, 1104`).
pub(super) fn refused_discard_outcome(shared: &ServiceShared, root: &Path, key: String) -> EnsureOutcome {
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key };
    }
    if is_abandoned_index(root, &is_rebuild_in_progress) {
        return EnsureOutcome::NoIndex { worktree: None, unbuilt: None };
    }
    hold_indexed(shared, root, key)
}
