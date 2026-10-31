//! `CommonDirAnswer::of`: ask git for a folder's common dir.

use std::path::Path;

use super::common_dir_answer::CommonDirAnswer;
use crate::shared::git::canonical_path;
use crate::sync::{Git, GitAnswer};

impl CommonDirAnswer {
    /// Runs `git rev-parse --git-common-dir` in `dir`. git prints the common dir relative to `dir` unless it is
    /// already absolute; the answer is canonical. `SystemGit` sets `LC_ALL=C`, so the English match on stderr holds.
    pub(super) fn of(git: &dyn Git, dir: &Path) -> CommonDirAnswer {
        match git.run(dir, &["rev-parse", "--git-common-dir"]) {
            GitAnswer::Ok(out) if !out.is_empty() => {
                let p = Path::new(&out);
                CommonDirAnswer::Dir(canonical_path(&if p.is_absolute() { p.to_path_buf() } else { dir.join(p) }))
            }
            GitAnswer::Exit { status: Some(128), stderr } if stderr.to_lowercase().contains("not a git repository") => {
                CommonDirAnswer::NotARepository
            }
            _ => CommonDirAnswer::Failed,
        }
    }
}
