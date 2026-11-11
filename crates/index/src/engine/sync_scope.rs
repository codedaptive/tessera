//! `SyncScope`: the paths one sync reconciles, and how they were chosen.

use ::repo_state::engine::sync_candidate::SyncCandidate;

/// What `sync_repo` or `sync_paths` hands `run_sync`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncScope {
    /// Every path to reconcile, sorted, each once.
    pub(super) candidates: Vec<SyncCandidate>,
    /// The fork's `filesChecked`: files discovery found for a whole-tree sync, paths named for a sync of paths.
    pub(super) files_checked: usize,
    /// Whole-tree discovery's paths for framework detection; named-path syncs use the store and additions.
    pub(super) scanned: Option<Vec<String>>,
    /// A whole-tree reconcile (git state is recorded as a full write) rather than named paths.
    pub(super) full: bool,
}
