//! `NodeDetail`: the columns and language a `BlastNode` lacks (fork store.ts `NodeDetail`).

/// What `find_orphans` adds to a `BlastNode` to make an `OrphanNode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeDetail {
    /// The node's language.
    pub language: String,
    /// The index's start column.
    pub start_column: u32,
    /// The index's end column.
    pub end_column: u32,
}
