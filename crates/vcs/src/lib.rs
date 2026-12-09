//! The version-control seam: the part of ccvcslib v0.6.8's public surface this workspace uses, re-exported. That is
//! the trait `Vcs`, its implementation `GitVcs`, the environment policy `GitEnvPolicy`, the ignore-rule answer types
//! `IgnoreRuleFile` and `IgnoreRole`, the call control `CallControl` (a deadline and a cancel handle), and the types
//! the questions answer with, `VcsError` and its `VcsFailure` among them.

pub use ccvcslib::{
    CallControl, ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy, GitVcs, IgnoreRole, IgnoreRuleFile,
    OwnRepository, PathContent, Revision, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, VcsFailure,
    WorkingCopyFiles, WorktreeLink,
};
