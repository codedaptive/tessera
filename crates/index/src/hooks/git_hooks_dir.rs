//! `git_hooks_dir`: where a project's git hooks live.

use std::path::{Path, PathBuf};

use ::repo_state::Git;

/// The fork's `gitHooksDir`: `git rev-parse --git-path hooks`, which honours `core.hooksPath` and a linked worktree's
/// shared hooks folder; absolute (git answers relative to `project_root`). `None` when not a repository.
pub(super) fn git_hooks_dir(git: &dyn Git, project_root: &Path) -> Option<PathBuf> {
    let answer = git.run(project_root, &["rev-parse", "--git-path", "hooks"]);
    let out = Path::new(answer.stdout()?);
    Some(if out.is_absolute() { out.to_path_buf() } else { project_root.join(out) })
}
