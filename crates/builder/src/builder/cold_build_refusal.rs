//! `ColdBuildRefusal`: why `admit_cold_build` refused a root, keeping the fork's kind of refusal
//! (4fdda779 worktree-lifecycle/seed.ts:798-809, the admission's `why`). Data only, with no behaviour of its own, so it
//! has no sibling tests file: admit_cold_build_tests.rs checks the values it carries.

/// A refused cold build. `git` is the fork's `why === 'git'`: a plain root (no git at or above it when it was
/// queued) that is now inside a git repository; `ensure` answers a bare `none` for it (seed.ts:1027), since a
/// root inside git is the worktree rule's to build. `git` is false for every other refusal (the root moved, an
/// unsafe index root, a sensitive or missing directory). `reason` is the text a caller shows or logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ColdBuildRefusal {
    pub(super) git: bool,
    pub(super) reason: String,
}
