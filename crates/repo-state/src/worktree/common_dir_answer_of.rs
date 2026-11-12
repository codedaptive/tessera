//! `CommonDirAnswer::of`: ask the version-control system for a folder's common dir.

use std::path::Path;

use super::common_dir_answer::CommonDirAnswer;
use ::shared::git::canonical_path;
use crate::{Vcs, VcsError};

impl CommonDirAnswer {
    /// Asks `Vcs::shared_store` in `dir`. The store comes back already joined onto `dir` (an absolute store as it
    /// is), so it is only made canonical here. Only NotAWorkingCopy means "not a repository".
    pub(super) fn of(vcs: &dyn Vcs, dir: &Path) -> CommonDirAnswer {
        match vcs.shared_store(dir) {
            Ok(store) => CommonDirAnswer::Dir(canonical_path(&store)),
            Err(VcsError::NotAWorkingCopy) => CommonDirAnswer::NotARepository,
            Err(_) => CommonDirAnswer::Failed,
        }
    }
}
