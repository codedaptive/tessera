//! `CommonDirAnswer::of`: ask the version-control system for a folder's common dir.

use std::path::Path;

use super::common_dir_answer::CommonDirAnswer;
use ::shared::git::canonical_path;
use crate::{Vcs, VcsError};

impl CommonDirAnswer {
    /// Asks `Vcs::shared_store` in `dir`. The store comes back relative to `dir` unless it is already absolute; the
    /// answer is made absolute against `dir` and canonical. Only NotAWorkingCopy means "not a repository".
    pub(super) fn of(vcs: &dyn Vcs, dir: &Path) -> CommonDirAnswer {
        match vcs.shared_store(dir) {
            Ok(store) => CommonDirAnswer::Dir(canonical_path(&dir.join(store))),
            Err(VcsError::NotAWorkingCopy) => CommonDirAnswer::NotARepository,
            Err(_) => CommonDirAnswer::Failed,
        }
    }
}
