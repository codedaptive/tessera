//! The version-control seam: the part of ccvcslib v0.2.1's public surface this workspace uses, re-exported. That is
//! the trait `Vcs`, its implementation `GitVcs`, the environment policy `GitEnvPolicy` and the types the questions
//! answer with, `VcsError` and its `VcsFailure` among them.

pub use ccvcslib::{
    ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy, GitVcs, OwnRepository,
    PathContent, Revision, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, VcsFailure,
    WorkingCopyFiles,
};
