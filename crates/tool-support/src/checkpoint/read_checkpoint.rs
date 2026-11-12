//! `read_checkpoint`: the checkpoint without a wait (fork 4fdda779 checkpoint.ts:266-271, :249-263).

use std::path::Path;

use ::repo_state::Vcs;

use super::{AnswerCheckpoint, Dirty};

/// head is the trimmed revision of `root`, `None` when vcs fails or answers blank; any dirty path makes `dirty`
/// `Unknown`, and a vcs failure counts as clean, as the fork's null hash does. `measure_pending` gives `pending`.
pub fn read_checkpoint(
    root: &Path,
    vcs: &dyn Vcs,
    measure_pending: impl FnOnce() -> Option<usize>,
) -> AnswerCheckpoint {
    let pending = measure_pending();
    let head = vcs
        .revision(root)
        .ok()
        .map(|revision| revision.0.trim().to_string())
        .filter(|head| !head.is_empty());
    let dirty = match vcs.dirty_paths(root) {
        Ok(paths) if !paths.is_empty() => Dirty::Unknown,
        Ok(_) | Err(_) => Dirty::None,
    };
    AnswerCheckpoint {
        head,
        dirty,
        pending,
        fresh: pending == Some(0),
        waited_ms: 0,
        timed_out: false,
        sync_error: None,
    }
}
