//! The root of the git working tree a directory is in.

use super::{canonical_path, git_output, nearest_existing_directory, GitEnvPolicy};
use std::path::{Path, PathBuf};

/// The toplevel of `dir`'s working tree (`git rev-parse --show-toplevel`, run in `dir`'s nearest existing
/// directory under `policy`), canonical, so a linked spelling of `dir` gives the real root. A linked worktree is
/// its own root. None outside git, or when git fails.
pub fn git_worktree_root(dir: &Path, policy: GitEnvPolicy) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(dir)?;
    let out = git_output(&cwd, &["rev-parse", "--show-toplevel"], policy)?;
    if out.is_empty() {
        return None;
    }
    Some(canonical_path(Path::new(&out)))
}
