//! `CommitDistance`: how far apart two commits are.

/// The distance the nearest-sibling choice orders by (SPEC item 12). `GitCommitDistance` asks git; tests hand in a
/// table.
pub trait CommitDistance {
    /// Commits between `a` and `b` in either direction; `None` when it cannot be computed (a commit the repository
    /// does not know, git failing).
    fn distance(&self, a: &str, b: &str) -> Option<u64>;
}
