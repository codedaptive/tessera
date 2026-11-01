//! Translate the sync client's wire outcome into the server-owned lifecycle seam.

use super::ProjectEnsureOutcome;
use crate::sync::EnsureOutcome;

/// Ready and Building preserve sync's exact root spelling. Sync's current NoIndex wire answer carries no
/// worktree or unbuilt metadata; mapping those fields requires the separately requested sync API update.
pub(super) fn project_ensure_outcome_from_sync(outcome: EnsureOutcome) -> ProjectEnsureOutcome {
    match outcome {
        EnsureOutcome::Ready { root } => ProjectEnsureOutcome::Ready { root: root.into() },
        EnsureOutcome::Building { root } => ProjectEnsureOutcome::Building { root: root.into() },
        EnsureOutcome::NoIndex { .. } => ProjectEnsureOutcome::default(),
    }
}
