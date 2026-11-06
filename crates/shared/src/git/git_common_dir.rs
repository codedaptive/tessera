//! The git common dir of the repository a directory is in: what makes two worktrees one repository.

use super::{canonical_path, git_output, nearest_existing_directory, GitEnvPolicy};
use std::path::{Path, PathBuf};

/// The canonical git common dir of `dir`'s repository (`git rev-parse --git-common-dir`, the `.git` every
/// worktree of one repository shares; a nested repository or submodule has its own). git may answer relative
/// to the directory it ran in, so a relative answer is resolved against that directory. None outside git.
pub fn git_common_dir(dir: &Path) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(dir)?;
    let out = git_output(
        &cwd,
        &["rev-parse", "--git-common-dir"],
        GitEnvPolicy::Lifecycle,
    )?;
    if out.is_empty() {
        return None;
    }
    Some(canonical_path(&cwd.join(out)))
}
