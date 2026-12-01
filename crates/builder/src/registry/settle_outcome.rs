//! What settling a record did (fork 4fdda779 project-registry.ts:387-390).

/// The result of `settle_project_if_unchanged` (the fork's `'removed' | 'updated' | 'kept' | 'changed' | 'gone'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleOutcome {
    /// The record was unchanged and removed, with its layer record.
    Removed,
    /// The record was unchanged and its common dir was rewritten.
    Updated,
    /// The record was unchanged and left as it is.
    Kept,
    /// The record differs from the expected one, or its file does not parse; left as it is.
    Changed,
    /// There is no record.
    Gone,
}
