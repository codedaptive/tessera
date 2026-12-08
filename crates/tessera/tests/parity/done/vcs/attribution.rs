//! Which code started a git call ccting made.

/// The code a git call is traced to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attribution {
    /// crates/vcs's own spawn (crates/vcs/src/git_run_with_input.rs:42): a question outside ccvcslib.
    CratesVcs,
    /// ccvcslib, which spawns git by design; carries the git subcommand.
    Ccvcslib(String),
    /// Neither: no known code asks git this.
    Unattributed,
}
