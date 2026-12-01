//! What a settle does with a record its decision saw unchanged (fork 4fdda779 project-registry.ts:367-374).

/// The decision `settle_project_if_unchanged` applies to an unchanged record (the fork's `RecordSettlement`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordSettlement {
    /// Drop the record, and the root's layer record with it.
    Remove,
    /// Record this as the root's git common dir; every other field stays.
    UpdateCommonDir(String),
    /// Leave the record as it is.
    Keep,
}
