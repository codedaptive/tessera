//! `revision_moved`: whether a folder's checked-out revision has moved since the index recorded one.

use super::revision_move::RevisionMove;
use ::ccvcslib::Vcs;
use ::store::LayerState;
use std::path::Path;

/// The move when the top layer (`states[0]`) records a revision and the folder's `HEAD` at `root` reads, is not
/// blank, and differs from it (server spec rule 55: a branch switch or a checkout). Both are compared as full ids,
/// trimmed. A recorded empty revision (a full write in flight) counts as moved whenever `HEAD` reads. No states, a
/// layer that never recorded a revision, or a `HEAD` that cannot be read or is blank: not moved.
pub fn revision_moved(vcs: &dyn Vcs, root: &Path, states: &[LayerState]) -> Option<RevisionMove> {
    let recorded = states.first()?.recorded_revision.as_deref()?.trim();
    let head = vcs.revision(root).ok()?;
    let head = head.0.trim();
    (!head.is_empty() && head != recorded)
        .then(|| RevisionMove { recorded: recorded.to_owned(), head: head.to_owned() })
}
