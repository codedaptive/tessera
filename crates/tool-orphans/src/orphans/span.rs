//! `Span`: a node's extent by line and column, as the own-span test compares it.

/// A node's extent: lines 1-based, columns as the index records them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Span {
    /// First line.
    pub(super) start_line: u32,
    /// Column of the first line where the node starts.
    pub(super) start_column: u32,
    /// Last line.
    pub(super) end_line: u32,
    /// Column of the last line where the node ends.
    pub(super) end_column: u32,
}
