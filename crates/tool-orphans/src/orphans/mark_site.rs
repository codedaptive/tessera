//! `MarkSite`: a declaration's position and name, as the test and entry attribute rules look it up.

/// A declaration's position and name, as the attribute rules look it up.
pub(super) struct MarkSite<'s> {
    /// The declaration's name.
    pub(super) name: &'s str,
    /// Its file.
    pub(super) path: &'s str,
    /// Its first line, 1-based.
    pub(super) start_line: u32,
    /// Its start column, when known (`None`: any column).
    pub(super) start_column: Option<u32>,
}
