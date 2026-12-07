//! `FoldPlan`: what one fold syncs.

use ::repo_state::Revision;
use ::watcher::ChangeSet;

/// What `fold_start` hands the fold: the revision it lands, the paths it syncs, and the dirty paths and scope digest
/// read at its start.
pub(super) struct FoldPlan {
    /// The revision checked out when the fold started; recorded as the base's commit once the paths are synced.
    pub(super) head: Revision,
    /// Every path the fold syncs, all in `changed` (disk and the store decide added, modified or removed).
    pub(super) changes: ChangeSet,
    /// The uncommitted paths at the fold's start: their indexed text may differ from `head`.
    pub(super) dirty: Vec<String>,
    /// The scope digest (`scope_digest`, server spec rule 11) read at the fold's start, before its sync reads scope;
    /// recorded with the revision when the fold reconciles the whole tree.
    pub(super) scope_digest: String,
}
