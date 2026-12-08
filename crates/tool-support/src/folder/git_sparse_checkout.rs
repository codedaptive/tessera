//! `git_sparse_checkout`: whether a git working tree is a sparse checkout.

use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, WorkTreeState};
use ::shared::git::default_vcs;

/// Whether the folder `root`, holding a repository entry of its own (`Vcs::own_repository` is `Embedded` or
/// `OtherWorkingCopy`), is a git sparse checkout: some path its index tracks is left out of the working tree
/// (skip-worktree, `WorkTreeState::LeftOut`). A sparse checkout whose patterns cover every path leaves nothing out and
/// answers false. The own-repository check comes first because git walks up: a plain folder nested in a sparse
/// repository would otherwise be answered from the parent's listing. Any error, or no repository entry, answers
/// false. Cost: a stat of the folder's entry, then, for a folder with a repository of its own, one whole-index
/// listing (`Vcs::tracked_entries`).
pub(crate) fn git_sparse_checkout(root: &Path) -> bool {
    let vcs = default_vcs();
    matches!(
        vcs.own_repository(root),
        Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
    ) && vcs.tracked_entries(root).is_ok_and(|entries| {
        entries
            .iter()
            .any(|entry| entry.state == WorkTreeState::LeftOut)
    })
}
