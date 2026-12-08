//! The version-control seam: the part of ccvcslib v0.6.3's public surface this workspace uses, re-exported. That is
//! the trait `Vcs` with its reads trait `VcsReads`, its implementation `GitVcs`, the environment policy
//! `GitEnvPolicy`, the ignore-rule answer types `IgnoreRuleFile` and `IgnoreRole`, and the types the questions answer
//! with, `VcsError` and its `VcsFailure` among them; and the bounded call: `GitVcs::under` with a `CallControl` (a
//! deadline, a cancel handle) gives a `GitVcsUnder`, which implements `Vcs` and answers `VcsError::Stopped` when its
//! call is stopped.

pub use ccvcslib::{
    CallControl, ChangeKind, ChangedPath, Changes, ChangesSince, GitEnvPolicy, GitVcs, GitVcsUnder, IgnoreRole,
    IgnoreRuleFile, OwnRepository, PathContent, Revision, SiblingWorkingCopy, UncommittedPath, Vcs,
    VcsError, VcsFailure, VcsReads, WorkingCopyFiles, WorktreeLink,
};
