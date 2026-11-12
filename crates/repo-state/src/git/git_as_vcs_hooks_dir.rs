//! `GitAsVcs::hooks_dir`: where the working copy's hooks live, asked through a `Git`.

use std::path::{Path, PathBuf};

use super::{GitAsVcs, VcsError};

impl GitAsVcs<'_> {
    /// `git rev-parse --git-path hooks` in `dir`, answered as `ask` answers. git prints it relative to `dir` unless
    /// it is absolute, so a relative answer is joined onto `dir` and an absolute one kept.
    pub fn hooks_dir(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.ask(dir, &["rev-parse", "--git-path", "hooks"]).map(|path| dir.join(path))
    }
}
