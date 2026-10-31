//! `CommonDirAnswer`: what `git rev-parse --git-common-dir` said for a folder.

use std::path::PathBuf;

/// The fork's `CommonDirAnswer`. `NotARepository` is git running and saying so (exit 128 with "not a git
/// repository"); `Failed` is every other failure, including the other exit-128 cases (a fatal config error, a
/// `safe.directory` refusal), which say nothing about whether the folder is a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CommonDirAnswer {
    Dir(PathBuf),
    NotARepository,
    Failed,
}
