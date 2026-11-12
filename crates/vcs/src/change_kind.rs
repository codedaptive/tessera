//! `ChangeKind`: how a path changed between two revisions.

/// What happened to one path between two revisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// The path exists in the later revision only.
    Added,
    /// The path exists in both, with different content or type.
    Changed,
    /// The path exists in the earlier revision only.
    Deleted,
}
