//! `TeardownVerdict`: what a judgement of one registered root found (fork 4fdda779 teardown.ts `Verdict`).

/// The fork's `Verdict`: a root is `Gone` only on positive evidence (its folder is absent, or its repository was
/// listed and holds no worktree that is the same directory); `Indeterminate` when that cannot be told, so the root
/// is kept and judged again by the next sweep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeardownVerdict {
    /// The root's folder is absent, or its repository lists no worktree that is its judged worktree.
    Gone,
    /// The repository lists the judged worktree. `common_dir`: the canonical common dir the record should take,
    /// set only when the worktree's own `.git` file led to it and the record's common dir is unset or not on disk.
    Live { common_dir: Option<String> },
    /// The repository could not be located, git could not list it, or the worktree or a listed one could not be checked.
    Indeterminate,
}
