//! `unheld_path_count`: how many of the repository's paths a sparse working copy does not hold.
//! No sibling test: it needs a real repository (team rule 11, kinds of test). The ZITs `zit_unheld_*`
//! (crates/tessera/tests/tools/partial_folder.rs) prove it on git and jj working copies.

use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, WorkTreeState};
use ::shared::git::default_vcs;

use super::{jj_sparse_prefixes, paths_outside_prefixes};

/// The paths of the repository the working copy at `root` (the index root itself) does not hold, a sparse folder's
/// missing part (SPEC-codegraph-server rule 3). Only a folder with a git repository entry of its own (`Embedded` or
/// `OtherWorkingCopy`) is counted, because git walks up and a folder nested in another repository would otherwise be
/// answered from the parent's listing; a jj working copy with no git entry of its own counts 0. A jj working copy
/// (`.jj/working_copy/tree_state` present) counts the paths of git's HEAD tree at `root` that its sparse prefixes leave
/// out (`paths_outside_prefixes`); no prefixes decoded counts 0. Otherwise git's sparse checkout counts its tracked
/// paths left out of the working tree (`WorkTreeState::LeftOut`), from one whole-index listing (`Vcs::tracked_entries`)
/// because a count is needed and ccvcslib has no count of left-out paths (`Vcs::is_sparse` answers only whether any
/// is). Any error counts 0.
pub fn unheld_path_count(root: &Path) -> usize {
    let vcs = default_vcs();
    if !matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)) {
        return 0;
    }
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !tree_state.exists() {
        return vcs.tracked_entries(root).map_or(0, |entries| {
            entries.iter().filter(|entry| entry.state == WorkTreeState::LeftOut).count()
        });
    }
    let Some(prefixes) = std::fs::read(tree_state).ok().and_then(|bytes| jj_sparse_prefixes(&bytes)) else {
        return 0;
    };
    if prefixes.is_empty() {
        return 0;
    }
    vcs.revision(root)
        .and_then(|revision| vcs.files_at_revision(root, &revision))
        .map_or(0, |entries| paths_outside_prefixes(entries.iter().map(|entry| entry.path.as_str()), &prefixes))
}
