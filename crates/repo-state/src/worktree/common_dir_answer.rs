//! `CommonDirAnswer`: what `Vcs::shared_store` said for a folder.

use std::path::PathBuf;

/// The fork's `CommonDirAnswer`. `NotARepository` is the version-control system saying so (`NotAWorkingCopy`;
/// for git, exit 128 with "not a git repository"); `Failed` is every other failure, including git's other exit-128
/// cases (a fatal config error, a `safe.directory` refusal), which say nothing about whether the folder is a
/// repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CommonDirAnswer {
    Dir(PathBuf),
    NotARepository,
    Failed,
}
