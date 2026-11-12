//! `Dirty`: what a checkpoint says about the uncommitted changes under the project root.

/// The fork prints a content hash of the uncommitted changes (fork 4fdda779 checkpoint.ts:19, :196-230), which needs
/// working-tree blob ids that `Vcs` does not answer; until it does, a dirty tree is `unknown` rather than a hash
/// (S-112).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dirty {
    /// Clean, outside git, or git failed: printed `none`, as the fork prints a null hash.
    None,
    /// Uncommitted changes exist: printed `unknown`.
    Unknown,
}
