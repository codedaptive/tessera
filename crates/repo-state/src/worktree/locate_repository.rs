//! `locate_repository`: a worktree's git common dir, from what `Vcs::worktree_link` reads in its `.git` entry or
//! taken from the record.

use std::fs;
use std::path::Path;

use super::LocatedRepository;
use crate::{Vcs, WorktreeLink};

/// The fork's `locateRepository` with `dotGitKind` and `readPrefixedLine` (teardown.ts:223-294, fork 4fdda779).
/// `vcs.worktree_link` reads `<worktree>/.git`: when it is a `gitdir: ` file whose admin dir's `commondir` names a
/// common dir, that common dir must be an existing directory (links followed), and comes back with
/// `from_git_file: true`. When `.git` is missing or a directory: `recorded_common_dir`, if it is an existing
/// directory, with `from_git_file: false`. `None` when the `.git` entry cannot be told (`Unknown`: an lstat error
/// other than absence, a link whose target cannot be reached, neither file nor directory, an unreadable file or a
/// first line that is not `gitdir: ` and a target), when `commondir` is unreadable or its first line empty, when
/// the common dir it names is not an existing directory, when `vcs` cannot answer, or when no recorded dir exists.
pub fn locate_repository(
    vcs: &dyn Vcs,
    worktree: &Path,
    recorded_common_dir: Option<&Path>,
) -> Option<LocatedRepository> {
    match vcs.worktree_link(worktree).ok()? {
        WorktreeLink::Linked { common, .. } => common
            .filter(|dir| is_existing_directory(dir))
            .map(|common_dir| LocatedRepository { common_dir, from_git_file: true }),
        WorktreeLink::Absent | WorktreeLink::Folder => recorded_common_dir
            .filter(|dir| is_existing_directory(dir))
            .map(|dir| LocatedRepository { common_dir: dir.to_path_buf(), from_git_file: false }),
        WorktreeLink::Unknown => None,
    }
}

fn is_existing_directory(dir: &Path) -> bool {
    fs::metadata(dir).is_ok_and(|meta| meta.is_dir())
}
